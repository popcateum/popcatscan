"""Private compiler transport. Only the Rust API has the canonical chain and database."""
import json
import re
import subprocess
from functools import partial
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import BoundedSemaphore
from time import monotonic

from verify import compile_target, creation_candidate, require, runtime_match

CATALOG = json.loads(Path(__file__).with_name("catalog.json").read_text())
VERSIONS = [build["version"] for build in CATALOG["builds"]]


SLOT = BoundedSemaphore(1)
COMPILE_TIMEOUT = 45


def compiler(version, data, *, deadline=None):
    # Keep queued jobs and the original short-version API compatible.
    version = CATALOG["releases"].get(version, version)
    require(version in VERSIONS, "Compiler release is unavailable")
    timeout = COMPILE_TIMEOUT if deadline is None else deadline - monotonic()
    if timeout <= 0:
        raise subprocess.TimeoutExpired("compile.cjs", COMPILE_TIMEOUT)
    result = subprocess.run(
        ["node", "--max-old-space-size=480", "compile.cjs", version],
        input=json.dumps(data).encode(), capture_output=True, timeout=timeout, check=False,
    )
    require(result.returncode == 0, result.stderr.decode(errors="replace")[:1500] if result.returncode == 2
            else "Compiler could not complete within its resource limits")
    output = json.loads(result.stdout)
    require(output["version"].split(".Emscripten")[0] == version, "Compiler release mismatch")
    return output["version"], output["contracts"]


class Handler(BaseHTTPRequestHandler):
    def send_json(self, status, value):
        body = json.dumps(value).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/compilers":
            return self.send_json(200, VERSIONS)
        self.send_error(404)

    def do_POST(self):
        if self.path not in ("/verify", "/vyper"):
            return self.send_error(404)
        if not SLOT.acquire(blocking=False):
            return self.send_json(503, {"error": "Compiler is busy; retry shortly"})
        try:
            length = int(self.headers.get("Content-Length", "0"))
            require(0 < length <= 6 * 1024 * 1024, "Verification request is too large")
            self.connection.settimeout(8)
            data = json.loads(self.rfile.read(length))
            if self.path == "/vyper":
                version, source = data["version"], data["source"]
                require(version in ("0.4.2", "0.4.3"), "Unsupported Vyper version")
                require(isinstance(source, str) and 0 < len(source.encode()) <= 98304, "Enter up to 96 KiB of Vyper source")
                result = subprocess.run(
                    [f"/opt/vyper-{version}/bin/python", "-I", "-B", "compile_vyper.py"],
                    input=json.dumps(source).encode(), capture_output=True, timeout=30, check=False,
                )
                require(result.returncode == 0, result.stderr.decode(errors="replace")[:2000] or "Vyper compilation failed")
                return self.send_json(200, json.loads(result.stdout))
            path, separator, name = data["contract"].rpartition(":")
            require(separator and name and path, "Expected source.sol:Contract")
            # The initial compilation and any import-order retry share one request budget.
            compile_request = partial(compiler, deadline=monotonic() + COMPILE_TIMEOUT)
            version, artifact, sources, abi = compile_target(data["input"], path, name, data["compiler"], compile_request)
            code = data["runtime"]
            require(isinstance(code, str) and re.fullmatch(r"0x(?:[a-fA-F0-9]{2})+", code),
                    "Empty or invalid deployed runtime")
            immutable = runtime_match(bytes.fromhex(code[2:]), artifact["evm"]["deployedBytecode"],
                                      data["input"]["settings"].get("metadata"))
            creation, arguments = creation_candidate(artifact, abi, data.get("constructorArguments"))
            return self.send_json(200, {"version": version, "sourcePaths": list(sources), "immutable": immutable,
                                        "abi": abi, "creation": creation, "arguments": arguments})
        except subprocess.TimeoutExpired:
            self.send_json(422, {"error": "Compilation exceeded its time limit"})
        except ValueError as exc:
            self.send_json(422, {"error": str(exc)[:1500] or "Invalid compiler input"})
        except (KeyError, TypeError, AttributeError, OverflowError, RecursionError):
            self.send_json(422, {"error": "Invalid Solidity Standard JSON or contract target"})
        finally:
            SLOT.release()


if __name__ == "__main__":
    ThreadingHTTPServer(("0.0.0.0", 8080), Handler).serve_forever()
