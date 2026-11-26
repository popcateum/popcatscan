"""Compile one in-memory source file in the private compiler container."""
import json
import resource
import sys
from pathlib import PurePath

resource.setrlimit(resource.RLIMIT_AS, (512 << 20, 512 << 20))
from vyper import compile_code
from vyper.compiler.input_bundle import JSONInputBundle
from vyper.exceptions import VyperException

try:
    source = json.load(sys.stdin)
    compiled = compile_code(
        source, contract_path="Contract.vy", input_bundle=JSONInputBundle({}, [PurePath(".")]),
        output_formats=["abi", "bytecode", "bytecode_runtime"],
    )
    print(json.dumps(compiled))
except (VyperException, ValueError, SyntaxError) as error:
    sys.exit(str(error)[:2000])
