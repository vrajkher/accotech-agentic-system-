"""Check extraction and graph validation using only the installed worker."""

import json
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as cwd:
    output = subprocess.run(
        [sys.argv[1], "csv", "test", "2026-03", "INR"],
        input=b"invoice,issuer,date,total,currency\nX,Example,2026-03-01,12,INR\n",
        capture_output=True,
        cwd=cwd,
        timeout=60,
        check=True,
    )
    data = json.loads(output.stdout)
    assert data["conforms"] and data["triples"] > 0
    assert data["records"][0]["values"]["total"] == "12.00"
