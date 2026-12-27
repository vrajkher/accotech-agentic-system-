"""Package the offline document processor from a clean Python environment."""

from pathlib import Path

from PyInstaller.__main__ import run

root = Path(__file__).resolve().parents[1]
target = root / "target"
args = [
    "--noconfirm",
    "--onedir",
    "--name",
    "accotech-documents",
    "--distpath",
    str(target / "doc-bin"),
    "--specpath",
    str(target),
    "--workpath",
    str(target / "doc-work"),
    "--add-data",
    str(root / "ontology" / "documents.ttl") + ":ontology",
]
for package in ("pyshacl", "rdflib", "pypdfium2", "pypdfium2_raw"):
    args.extend(["--collect-all", package])
run([*args, str(root / "workers" / "documents.py")])
