#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Regenerate the offline code lists from downloaded IANA and ISO registries."""
import argparse
import hashlib
from pathlib import Path
import re

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("iana", type=Path)
p.add_argument("iso15924", type=Path)
p.add_argument("--output", type=Path, default=Path(__file__).resolve().parents[1] / "registry")
args = p.parse_args()
iana = args.iana.read_text(encoding="utf-8")
iso = args.iso15924.read_text(encoding="utf-8-sig")
languages = set()
for record in iana.split("%%"):
    fields = dict(line.split(": ", 1) for line in record.splitlines() if ": " in line and not line.startswith(" "))
    code = fields.get("Subtag", "")
    if fields.get("Type") == "language" and re.fullmatch("[a-z]{2,3}", code):
        languages.add(code)
scripts = {
    row.split(";", 1)[0].lower() for row in iso.splitlines()
    if re.match(r"^[A-Za-z]{4};", row)
}
# Private-use endpoints are reserved; their declarations are checked separately.
scripts -= {f"qa{a}{b}" for a in "ab" for b in "abcdefghijklmnopqrstuvwxyz" if (a,b) <= ("b","x")}
assert len(languages) > 7000 and {"en","es","sa","cmn","txb"} <= languages
assert len(scripts) > 180 and {"latn","deva","thai","brah","teng","zzzz","jpan","hans","hant"} <= scripts
args.output.mkdir(parents=True, exist_ok=True)
for name, values in [("languages.txt", languages), ("scripts.txt", scripts)]:
    (args.output / name).write_text("\n".join(sorted(values)) + "\n", encoding="utf-8")
print(f"{len(languages)} language codes; {len(scripts)} script codes")
for path in [args.iana, args.iso15924]:
    print(f"{path.name}: SHA-256 {hashlib.sha256(path.read_bytes()).hexdigest()}")
print(iana.splitlines()[0])
