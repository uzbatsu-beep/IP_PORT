"""Stage official IEEE CSVs for the existing IP_PORT manual importer.

No scan data is transmitted. No app cache or source files are modified.
Run with Python 3.10+ and internet access.
"""
import argparse
import csv
import hashlib
import io
import json
from datetime import datetime, timezone
from pathlib import Path
import re
from urllib.parse import urlparse
from urllib.request import urlopen

SOURCES = {
    "MA-L": ("https://standards-oui.ieee.org/oui/oui.csv", "oui.csv", 6),
    "MA-M": ("https://standards-oui.ieee.org/oui28/mam.csv", "mam.csv", 7),
    "MA-S": ("https://standards-oui.ieee.org/oui36/oui36.csv", "oui36.csv", 9),
}
MAX_BYTES = 16 * 1024 * 1024
MAX_ROWS = 150_000


def validate(data, kind, width):
    if not data or len(data) > MAX_BYTES:
        raise ValueError("Empty or oversized IEEE CSV")
    reader = csv.DictReader(io.StringIO(data.decode("utf-8-sig"), newline=""))
    required = {"Registry", "Assignment", "Organization Name"}
    if not required.issubset(reader.fieldnames or []):
        raise ValueError("Invalid IEEE CSV columns")
    assignments = set()
    for number, row in enumerate(reader, 1):
        if number > MAX_ROWS:
            raise ValueError("Too many IEEE CSV rows")
        prefix = (row.get("Assignment") or "").strip().upper()
        owner = (row.get("Organization Name") or "").strip()
        if ((row.get("Registry") or "").strip() != kind
                or not re.fullmatch(rf"[0-9A-F]{{{width}}}", prefix)
                or not owner):
            raise ValueError(f"Invalid {kind} row {number}")
        if prefix in assignments:
            raise ValueError(f"Duplicate {kind} assignment {prefix}")
        assignments.add(prefix)
    if not assignments:
        raise ValueError("Empty registry")
    return len(assignments)


def download(url):
    with urlopen(url, timeout=30) as response:
        final = urlparse(response.geturl())
        if final.scheme != "https" or final.hostname != "standards-oui.ieee.org":
            raise ValueError("Unexpected IEEE download destination")
        return response.read(MAX_BYTES + 1)


def stage(directory, fetch=download):
    directory = Path(directory)
    if directory.exists():
        raise FileExistsError(f"Choose a new staging directory: {directory}")
    files = {}
    manifest = {"retrieved_at": datetime.now(timezone.utc).isoformat(), "files": []}
    for kind, (url, name, width) in SOURCES.items():
        data = fetch(url)
        count = validate(data, kind, width)
        files[name] = data
        manifest["files"].append({
            "kind": kind, "source": url, "name": name, "entries": count,
            "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data),
        })
    # All three sources must validate before anything is staged.
    directory.mkdir(parents=True, exist_ok=False)
    for name, data in files.items():
        (directory / name).write_bytes(data)
    (directory / "manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
    )
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", help="New folder for the three validated CSVs")
    args = parser.parse_args()
    try:
        manifest = stage(args.directory)
    except (OSError, ValueError) as error:
        parser.exit(1, f"IEEE download failed: {error}\n")
    print(json.dumps(manifest, indent=2))
    print("Import each CSV through IP_PORT Knowledge Base > Import IEEE CSV.")


if __name__ == "__main__":
    main()
