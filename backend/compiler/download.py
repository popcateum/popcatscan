"""Install pinned official Solidity builds while building the isolated compiler image."""
import hashlib
import json
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


ROOT = Path(__file__).resolve().parent


def install(build, source):
    target = ROOT / "compilers" / build["path"]
    if target.exists() and hashlib.sha256(target.read_bytes()).hexdigest() == build["sha256"]:
        return
    for attempt in range(3):
        try:
            with urllib.request.urlopen(source + "/" + build["path"], timeout=60) as response:
                binary = response.read(40 * 1024 * 1024 + 1)
            if hashlib.sha256(binary).hexdigest() != build["sha256"]:
                raise ValueError("Compiler checksum mismatch: " + build["version"])
            temporary = target.with_suffix(".tmp")
            temporary.write_bytes(binary)
            temporary.replace(target)
            return
        except (OSError, ValueError):
            if attempt == 2:
                raise


if __name__ == "__main__":
    catalog = json.loads((ROOT / "catalog.json").read_text())
    (ROOT / "compilers").mkdir(exist_ok=True)
    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(lambda build: install(build, catalog["source"]), catalog["builds"]))
    print(f"Installed {len(catalog['builds'])} checksum-verified Solidity builds.")
