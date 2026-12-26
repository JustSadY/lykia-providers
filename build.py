"""Build the independent provider. Sign locally only when an explicit key is supplied."""
import argparse, base64, hashlib, json, os
from pathlib import Path
import subprocess

os.chdir(Path(__file__).resolve().parent)
parser = argparse.ArgumentParser()
parser.add_argument("--sign", type=Path, help="Path to the publisher's private Ed25519 PEM, outside the repository")
args = parser.parse_args()
descriptor = json.loads(Path("descriptor.json").read_text(encoding="utf-8"))
manifest = descriptor["manifest"]
branch = manifest["id"].lstrip("@")
target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
subprocess.run(["cargo","build","--locked","--release","--target","wasm32-unknown-unknown","--target-dir",str(target)],check=True)
data = (target / "wasm32-unknown-unknown/release" / ("lykia_"+branch+".wasm")).read_bytes()
if not data.startswith(b"\x00asm\x01\0\0\0") or len(data)>1048576:
    raise ValueError("Invalid wasm or size")
digest=hashlib.sha256(data).hexdigest()
print(branch, descriptor["version"], len(data), digest)
if args.sign:
    key=args.sign.resolve()
    if Path.cwd() in key.parents:
        raise ValueError("Use a private key outside the repository")
    artifact=Path("provider.wasm")
    artifact.write_bytes(data)
    sig=subprocess.check_output(["openssl","pkeyutl","-sign","-rawin","-inkey",str(key),"-in",str(artifact)])
    entry={k:manifest[k] for k in ("id","name","capabilities")}
    entry.update(version=descriptor["version"],branch=branch,hash=digest,signature=base64.b64encode(sig).decode("ascii"))
    Path("release.json").write_text(json.dumps(entry,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
