"""Exercise every advertised compiler against real bytecode, including legacy builds."""
import copy
import subprocess
import sys
import unittest
from pathlib import Path
from time import monotonic
from unittest.mock import Mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src" / "blockchain_live"))
from worker import CATALOG, VERSIONS, compiler
from verify import compile_target, creation_candidate, runtime_match


class CompilerTests(unittest.TestCase):
    def test_circular_imports_retry_with_full_source_traversal(self):
        source = {
            "language": "Solidity",
            "sources": {
                "IRegistry.sol": {"content": 'import {Events} from "./IRegistryEvents.sol"; interface IRegistry is Events {}'},
                "IRegistryEvents.sol": {"content": 'import {IRegistry} from "./IRegistry.sol"; interface Events { event Changed(IRegistry registry); }'},
                "Reverse.sol": {"content": 'import {Events} from "./IRegistryEvents.sol"; contract Reverse is Events { function answer() public pure returns (uint) { return 42; } }'},
            },
            "settings": {"optimizer": {"enabled": True, "runs": 200},
                         "outputSelection": {"*": {"*": ["metadata", "evm.bytecode.object", "evm.deployedBytecode.object"]}}},
        }
        version, baseline = compiler("0.8.25", source)
        selections = []

        def compile_once(release, data):
            selections.append(copy.deepcopy(data["settings"]["outputSelection"]))
            build_version, contracts = compiler(release, data)
            self.assertEqual(list(contracts), ["Reverse.sol"])
            return build_version, contracts

        actual, target, sources, abi = compile_target(
            copy.deepcopy(source), "Reverse.sol", "Reverse", "0.8.25", compile_once)
        self.assertEqual(len(selections), 2)
        self.assertEqual(list(selections[0]), ["Reverse.sol"])
        self.assertEqual(selections[1], {"*": {"*": []}, **selections[0]})
        self.assertEqual(actual, version)
        self.assertEqual(set(sources), set(source["sources"]))
        self.assertIn("answer", [entry["name"] for entry in abi])
        expected = baseline["Reverse.sol"]["Reverse"]
        self.assertEqual(target["metadata"], expected["metadata"])
        self.assertEqual(target["evm"]["bytecode"], expected["evm"]["bytecode"])
        runtime = target["evm"]["deployedBytecode"]
        code = bytes.fromhex(expected["evm"]["deployedBytecode"]["object"])
        self.assertEqual(runtime_match(code, runtime), {})
        with self.assertRaisesRegex(ValueError, "runtime or Solidity source metadata differs"):
            runtime_match(bytes([code[0] ^ 1]) + code[1:], runtime)

    def test_only_base_order_error_retries_once(self):
        source = {"language": "Solidity", "sources": {"Example.sol": {"content": "contract Example {}"}}}
        order = "Definition of base has to precede definition of derived contract"
        for error, attempts in [(order, 2), ("ParserError: invalid source\n" + order, 1),
                                ("Compiler could not complete within its resource limits", 1)]:
            with self.subTest(error=error):
                fail = Mock(side_effect=ValueError(error))
                with self.assertRaises(ValueError) as raised:
                    compile_target(copy.deepcopy(source), "Example.sol", "Example", "0.8.25", fail)
                self.assertEqual(str(raised.exception), error)
                self.assertEqual(fail.call_count, attempts)

    def test_expired_request_cannot_start_another_compiler(self):
        with self.assertRaises(subprocess.TimeoutExpired):
            compiler("0.8.25", {}, deadline=monotonic() - 1)

    def test_advertised_builds_compile_and_verify(self):
        source = {
            "language": "Solidity",
            "sources": {"Example.sol": {"content": "pragma solidity >=0.4.11; contract Example { function answer() public returns (uint) { return 42; } }"}},
            "settings": {"optimizer": {"enabled": True, "runs": 200}},
        }
        for build in VERSIONS:
            with self.subTest(compiler=build):
                version, artifact, sources, abi = compile_target(
                    copy.deepcopy(source), "Example.sol", "Example", build, compiler)
                self.assertEqual(version.split(".Emscripten")[0], build)
                self.assertEqual(list(sources), ["Example.sol"])
                self.assertEqual(abi[0]["name"], "answer")
                runtime = artifact["evm"]["deployedBytecode"]
                code = bytes.fromhex(runtime["object"])
                self.assertEqual(runtime_match(code, runtime), {})
                init, args = creation_candidate(artifact, abi, None)
                self.assertTrue(init and len(init) > 2)
                self.assertEqual(args, "0x")
                with self.assertRaises(ValueError):
                    runtime_match(code[:-3] + bytes([code[-3] ^ 1]) + code[-2:], runtime)
                with self.assertRaises(ValueError):
                    runtime_match(bytes([code[0] ^ 1]) + code[1:], runtime)

    def test_large_standard_json_matches_small_input(self):
        # The public verifier accepts inline sources up to 4 MiB. Exercise
        # solc-js with an input larger than the Seaport navigator sources.
        source = {
            "language": "Solidity",
            "sources": {"Large.sol": {"content": "pragma solidity 0.8.24; contract Large { function answer() public pure returns (uint) { return 42; } }"}},
            "settings": {"metadata": {"bytecodeHash": "none"}},
        }
        def build(data):
            return compile_target(data, "Large.sol", "Large", "0.8.24", compiler)
        _, small, _, expected_abi = build(copy.deepcopy(source))
        source["sources"]["Large.sol"]["content"] += "\n// " + "x" * (1536 * 1024) + " 한글"
        _, large, sources, abi = build(source)
        self.assertEqual(sources["Large.sol"], source["sources"]["Large.sol"]["content"])
        self.assertEqual(abi, expected_abi)
        self.assertEqual(large["evm"], small["evm"])

    def test_metadata_free_deployments(self):
        for version, metadata in (("0.7.6", {"bytecodeHash": "none"}),
                                  ("0.8.30", {"bytecodeHash": "none", "appendCBOR": False})):
            with self.subTest(version=version):
                source = {
                    "language": "Solidity",
                    "sources": {"Factory.sol": {"content": """
                        contract Factory {
                            address public immutable self = address(this);
                            function owner() external view returns (address) { return self; }
                        }
                    """}},
                    "settings": {"metadata": metadata},
                }
                _, artifact, _, abi = compile_target(source, "Factory.sol", "Factory", version, compiler)
                runtime = artifact["evm"]["deployedBytecode"]
                code = bytearray.fromhex(runtime["object"])
                key, refs = next(iter(runtime["immutableReferences"].items()))
                self.assertGreaterEqual(len(refs), 2)
                value = bytes.fromhex("00" * 12 + "ab" * 20)
                for ref in refs:
                    code[ref["start"]:ref["start"] + 32] = value
                self.assertEqual(runtime_match(code, runtime, metadata), {key: "0x" + value.hex()})
                self.assertEqual(creation_candidate(artifact, abi, None),
                                 ("0x" + artifact["evm"]["bytecode"]["object"], "0x"))
                with self.assertRaises(ValueError):
                    runtime_match(code, runtime)
                for offset in (0, -1, refs[0]["start"]):
                    altered = code.copy()
                    altered[offset] ^= 1
                    with self.assertRaises(ValueError):
                        runtime_match(altered, runtime, metadata)

    def test_constructor_arguments(self):
        target = {"evm": {"bytecode": {"object": "6000"}}}
        abi = [{"type": "constructor", "inputs": [{"type": "uint256"}]}]
        args = "ab" * 32
        self.assertEqual(creation_candidate(target, abi, None), (None, None))
        self.assertEqual(creation_candidate(target, abi, args), ("0x6000", "0x" + args))
        self.assertEqual(creation_candidate(target, abi, "0x" + args.upper()), ("0x6000", "0x" + args))
        for invalid in ["0x", "abcd", "zz" * 32]:
            with self.assertRaises(ValueError):
                creation_candidate(target, abi, invalid)
        with self.assertRaises(ValueError):
            creation_candidate(target, [], args)

    def test_original_short_versions_remain_supported(self):
        source = {"language": "Solidity", "sources": {"Empty.sol": {"content": "pragma solidity >=0.8.0; contract Empty {}"}}}
        for release in ("0.8.5", "0.8.10", "0.8.30"):
            version, _ = compiler(release, source)
            self.assertEqual(version.split(".Emscripten")[0], CATALOG["releases"][release])

    def test_unknown_build_is_rejected(self):
        for version in ("0.8.30+commit.00000000", "../../compile.cjs", "0.8.999"):
            with self.assertRaisesRegex(ValueError, "unavailable"):
                compiler(version, {})


if __name__ == "__main__":
    unittest.main()
