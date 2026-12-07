"""Exercise every advertised compiler against real bytecode, including legacy builds."""
import copy
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src" / "blockchain_live"))
from worker import CATALOG, VERSIONS, compiler
from verify import compile_target, runtime_match


class CompilerTests(unittest.TestCase):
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
                with self.assertRaises(ValueError):
                    runtime_match(bytes([code[0] ^ 1]) + code[1:], runtime)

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
