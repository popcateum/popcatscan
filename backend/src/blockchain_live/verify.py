#!/usr/bin/env python3
"""Verify Solidity Standard JSON against an indexed deployment using a versioned solc container."""

import argparse
import base64
import json
import re
import subprocess
import sys
import urllib.request
from pathlib import Path


def run(command, data=None, timeout=90):
    result = subprocess.run(command, cwd=Path(__file__).resolve().parents[3], input=data, capture_output=True, timeout=timeout)
    if result.returncode:
        raise ValueError(result.stderr.decode(errors="replace")[:700] or "Command failed")
    return result.stdout.decode()


def require(ok, message):
    if not ok:
        raise ValueError(message)


def compiler(version, contract_input):
    require(re.fullmatch(r"0\.[0-9]{1,2}\.[0-9]{1,3}", version), "Use a release such as 0.8.5")
    image = "ethereum/solc:" + version
    inspect = ["docker", "image", "inspect", "--format", "{{.Id}}", image]
    try:
        digest = run(inspect).strip()
    except ValueError:
        run(["docker", "pull", "--platform", "linux/amd64", image])
        digest = run(inspect).strip()
    require(re.fullmatch(r"sha256:[a-f0-9]{64}", digest), "Unable to resolve compiler image")
    command = ["docker", "run", "--rm", "-i", "--platform", "linux/amd64", "--network", "none",
               "--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
               "--pids-limit", "64", "--cpus", "1", "--memory", "512m", digest]
    ident = re.search(r"Version: (\S+)", run(command + ["--version"]))
    require(ident and ident[1].startswith(version + "+commit."), "Compiler version mismatch")
    build = json.loads(run(command + ["--standard-json"], json.dumps(contract_input).encode()))
    for problem in build.get("errors", []):
        require(problem.get("severity") != "error", problem.get("message", "Compilation failed"))
    return ident[1], build["contracts"]


def runtime_match(deployed, artifact, metadata=None):
    """Compare every byte, including any compiler trailer emitted for these settings."""
    template = bytearray.fromhex(artifact["object"])
    require(template and len(template) == len(deployed), "Deployed runtime size differs")
    metadata = metadata or {}
    code_end = len(template)
    if metadata.get("appendCBOR") is not False:
        trailer_size = int.from_bytes(template[-2:], "big")
        code_end -= trailer_size + 2
        require(trailer_size > 0 and code_end > 0, "Invalid Solidity metadata trailer")
        trailer = template[code_end:-2]
        if metadata.get("bytecodeHash") == "none":
            require(b"dsolc" in trailer, "Missing Solidity compiler version")
        else:
            require(any(tag in trailer for tag in (b"dipfs", b"ebzzr0", b"ebzzr1")),
                    "Missing Solidity metadata hash for the selected compiler settings")
    values = {}
    ranges = []
    for variable, refs in artifact.get("immutableReferences", {}).items():
        for ref in refs:
            start, length = ref["start"], ref["length"]
            end = start + length
            require(length == 32 and 0 <= start < end <= code_end,
                    "Invalid compiler immutable range")
            require(not any(template[start:end]), "Immutable placeholder is not empty")
            ranges.append((start, end))
            value = deployed[start:end]
            require(values.setdefault(variable, "0x" + value.hex()) == "0x" + value.hex(),
                    "Constructor immutable values differ between references")
            template[start:end] = value
    ranges.sort()
    require(all(a[1] <= b[0] for a, b in zip(ranges, ranges[1:])), "Overlapping immutables")
    require(template == deployed, "Compiled runtime or Solidity source metadata differs from the deployed contract")
    return values


def compile_target(contract_input, source_path, name, version, compile_fn):
    require(contract_input["language"] == "Solidity", "Only Solidity source input is supported")
    sources = contract_input["sources"]
    require(sources and all(isinstance(v, dict) and isinstance(v.get("content"), str) and
                            "urls" not in v for v in sources.values()), "Inline source contents are required")
    require(source_path in sources, "Contract source file is missing")
    settings = contract_input.setdefault("settings", {})
    require(not settings.get("stopAfter"), "Full compilation is required")
    outputs = ["metadata", "evm.bytecode.object", "evm.deployedBytecode.object",
               "evm.deployedBytecode.immutableReferences"]
    target_outputs = {source_path: {name: outputs}}
    settings["outputSelection"] = target_outputs
    try:
        version, build = compile_fn(version, contract_input)
    except ValueError as exc:
        diagnostic = str(exc).partition("\n")[0].strip().removeprefix("TypeError: ").removesuffix(".")
        if diagnostic != "Definition of base has to precede definition of derived contract":
            raise
        # solc #12932: selecting a single root can change traversal of circular imports.
        # Visit all source units but emit artifacts only for the requested contract.
        settings["outputSelection"] = {"*": {"*": []}, **target_outputs}
        version, build = compile_fn(version, contract_input)
    require(name in build.get(source_path, {}), "Contract target was not found in the compiled source")
    target = build[source_path][name]
    metadata = json.loads(target["metadata"])
    bound_sources = {p: sources[p]["content"] for p in metadata["sources"]}
    require(metadata["settings"]["compilationTarget"] == {source_path: name}, "Unexpected compilation target")
    abi = metadata["output"]["abi"]
    require(isinstance(abi, list), "Missing compiler-generated ABI")
    return version, target, bound_sources, abi


def creation_candidate(target, abi, arguments):
    """Return the two components to compare with the indexed deployment input."""
    inputs = next((entry["inputs"] for entry in abi if entry["type"] == "constructor"), [])
    if not arguments and inputs:
        return None, None
    raw = (arguments or "").lower().removeprefix("0x")
    require(re.fullmatch(r"(?:[0-9a-f]{64})*", raw) and len(raw) >= 64 * len(inputs),
            "Expected ABI-encoded constructor arguments")
    require(inputs or not raw, "This constructor takes no arguments")
    code = target["evm"]["bytecode"]["object"]
    if not re.fullmatch(r"(?:[0-9a-fA-F]{2})+", code):
        return None, None
    return "0x" + code.lower(), "0x" + raw


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--env-file", required=True, help="Compose environment file for the live instance")
    parser.add_argument("--compiler", required=True, help="Pinned Solidity release, e.g. 0.8.5")
    parser.add_argument("--address", required=True)
    parser.add_argument("--contract", required=True, help="Source path and contract name, e.g. contracts/WPOP.sol:WPOP")
    parser.add_argument("--input", type=Path, required=True, help="Solidity Standard JSON with all source contents")
    parser.add_argument("--constructor-args", help="ABI-encoded constructor arguments in hex for an exact match")
    parser.add_argument("--check-only", action="store_true", help="Compare on chain without writing the registry")
    args = parser.parse_args()
    address = args.address.lower()
    require(re.fullmatch(r"0x[0-9a-f]{40}", address), "Invalid Ethereum address")
    source_path, separator, name = args.contract.rpartition(":")
    require(separator and source_path and name, "Expected source.sol:Contract")
    require(args.input.stat().st_size <= 4 * 1024 * 1024, "Input exceeds 4 MiB")
    contract_input = json.loads(args.input.read_bytes())
    version, target, bound_sources, abi = compile_target(contract_input, source_path, name, args.compiler, compiler)
    compose = ["docker", "compose", "--env-file", str(Path(args.env_file).resolve())]
    config = json.loads(run(compose + ["config", "--format", "json"]))["services"]
    node = config["api"]["environment"]["RPC_URL"]
    chain_id = int(config["api"]["environment"]["CHAIN_ID"])
    db = config["db"]["environment"]
    psql = compose + ["exec", "-T", "db", "psql", "-XAtq", "--set=ON_ERROR_STOP=1",
                      "--username", db["POSTGRES_USER"], "--dbname", db["POSTGRES_DB"]]

    def rpc(method, params):
        payload = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
        request = urllib.request.Request(node, data=payload, headers={"Content-Type": "application/json"})
        with urllib.request.urlopen(request, timeout=8) as reply:
            response = json.load(reply)
        require(response.get("id") == 1 and "result" in response, "RPC unavailable for " + method)
        return response["result"]

    data = run(psql, b"""
        SELECT json_build_object('height',number,'hash',hash,
        'chainId',(SELECT value FROM explorer_meta WHERE key='chain_id'),
        'genesis',(SELECT value FROM explorer_meta WHERE key='genesis_hash'),
        'mode',(SELECT value FROM explorer_meta WHERE key='data_mode'))
        FROM blocks ORDER BY number DESC LIMIT 1;
    """).strip()
    require(data, "The indexer has no confirmed block")
    anchor = json.loads(data)
    require(anchor["mode"] == "live" and int(anchor["chainId"]) == chain_id == int(rpc("eth_chainId", []), 16),
            "Verification requires a matching live chain and database")
    require(rpc("eth_getBlockByNumber", ["0x0", False])["hash"] == anchor["genesis"],
            "RPC genesis differs from the indexed network")
    code = rpc("eth_getCode", [address, {"blockHash": anchor["hash"], "requireCanonical": True}])
    require(isinstance(code, str) and re.fullmatch(r"0x(?:[a-fA-F0-9]{2})+", code), "No deployed runtime at this block")
    values = runtime_match(bytes.fromhex(code[2:]), target["evm"]["deployedBytecode"],
                           contract_input["settings"].get("metadata"))
    creation, arguments = creation_candidate(target, abi, args.constructor_args)
    creation_tx = None
    if creation:
        # Both components have been validated as hex and the height comes from PostgreSQL.
        query = f"SELECT public.match_contract_creation('{address}',{anchor['height']},'{creation}','{arguments}');"
        creation_tx = run(psql, query.encode()).strip() or None
    require(not args.constructor_args or creation_tx,
            "No indexed direct deployment matches the creation code and supplied constructor arguments")
    code_hash = rpc("web3_sha3", [code])
    require(isinstance(code_hash, str) and re.fullmatch(r"0x[a-f0-9]{64}", code_hash), "Invalid runtime code hash")
    require(rpc("eth_getBlockByNumber", [hex(anchor["height"]), False])["hash"] == anchor["hash"],
            "Verification block was reorganized; retry")
    record = {"address": address, "name": name, "compiler": version, "block": anchor["height"],
              "hash": anchor["hash"], "codeHash": code_hash, "path": source_path, "sources": bound_sources,
              "input": contract_input, "values": values, "abi": abi,
              "creationTx": creation_tx, "arguments": arguments if creation_tx else None,
              "prefix": creation[:66] if creation_tx else None}
    if not args.check_only:
        # Base64 encodes the complete JSON argument. No user source text becomes SQL.
        encoded = base64.b64encode(json.dumps(record).encode()).decode()
        query = """
        WITH payload AS (SELECT convert_from(decode('%s','base64'),'UTF8')::jsonb j)
        INSERT INTO live_verified_contracts(address,name,compiler,block_number,block_hash,code_hash,
            source_path,sources,compiler_input,immutable_values,abi,creation_tx_hash,constructor_arguments,creation_prefix)
        SELECT j->>'address',j->>'name',j->>'compiler',b.number,b.hash,j->>'codeHash',
            j->>'path',j->'sources',j->'input',j->'values',j->'abi',j->>'creationTx',j->>'arguments',j->>'prefix'
        FROM payload JOIN blocks b ON b.number=(j->>'block')::bigint AND b.hash=j->>'hash'
        WHERE public.lock_canonical_block(b.hash,b.number)
        ON CONFLICT (address) DO UPDATE SET name=EXCLUDED.name, compiler=EXCLUDED.compiler,
            verified_at=now(), block_number=EXCLUDED.block_number, block_hash=EXCLUDED.block_hash,
            code_hash=EXCLUDED.code_hash,source_path=EXCLUDED.source_path,sources=EXCLUDED.sources,
            compiler_input=EXCLUDED.compiler_input,immutable_values=EXCLUDED.immutable_values,abi=EXCLUDED.abi,
            creation_tx_hash=EXCLUDED.creation_tx_hash,constructor_arguments=EXCLUDED.constructor_arguments,
            creation_prefix=EXCLUDED.creation_prefix
        WHERE live_verified_contracts.code_hash <> EXCLUDED.code_hash
           OR (live_verified_contracts.creation_tx_hash IS NULL AND EXCLUDED.creation_tx_hash IS NOT NULL)
           OR NOT EXISTS (SELECT FROM blocks WHERE hash=live_verified_contracts.block_hash
                          AND number=live_verified_contracts.block_number)
        RETURNING address;
        """ % encoded
        require(run(psql, query.encode()).strip() == address, "Contract already verified or verification block changed")
    action = "Matched" if args.check_only else "Registered"
    print(f"{action} {source_path}:{name} at {address} on chain {chain_id}, block {anchor['height']}.")
    print(f"Exact Match · {creation_tx}" if creation_tx else "Runtime Match")
    print(f"Runtime hash {code_hash} · {len(values)} constructor immutable(s).")


if __name__ == "__main__":
    try:
        main()
    except (KeyError, ValueError, OSError, subprocess.SubprocessError) as error:
        print(f"Verification failed: {error}", file=sys.stderr)
        sys.exit(1)
