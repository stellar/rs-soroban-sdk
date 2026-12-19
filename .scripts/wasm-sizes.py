#!/usr/bin/env python3
"""Report the sizes of the contract Wasm files in a directory.

Usage: wasm-sizes.py <title> <dir> <csv-out>

Finds every Soroban contract .wasm under <dir>, skipping cargo's deps/
duplicates and any Wasm that is not a contract (has no contractenvmetav0
section). Each is named <top-level directory under <dir>>/<file name>. Prints
a markdown table to stdout, sorted by code section size, and writes the same
numbers to <csv-out>.

The columns are the payload sizes of the Wasm code section, data section, and
each custom section by name (summed when a name repeats), matching the sizes
printed by `wasm-objdump -h`, followed by the file size.
"""

import csv
import sys
from pathlib import Path

CUSTOM, CODE, DATA = 0, 10, 11


def leb128(b, i):
    result = shift = 0
    while True:
        byte = b[i]
        i += 1
        result |= (byte & 0x7F) << shift
        shift += 7
        if not byte & 0x80:
            return result, i


def sections(b):
    """Yields (id, payload size, custom section name) for each section."""
    assert b[:4] == b"\0asm", "not a wasm file"
    i = 8
    while i < len(b):
        id = b[i]
        size, i = leb128(b, i + 1)
        name = None
        if id == CUSTOM:
            name_len, name_start = leb128(b, i)
            name = b[name_start : name_start + name_len].decode()
        yield id, size, name
        i += size


def main():
    title, dir, csv_out = sys.argv[1], Path(sys.argv[2]), sys.argv[3]
    rows = []
    for path in sorted(dir.rglob("*.wasm")):
        rel = path.relative_to(dir)
        if "deps" in rel.parts:
            continue
        b = path.read_bytes()
        sizes = {}
        for id, size, name in sections(b):
            col = name if id == CUSTOM else {CODE: "code", DATA: "data"}.get(id)
            if col:
                sizes[col] = sizes.get(col, 0) + size
        if "contractenvmetav0" not in sizes:
            continue
        sizes["file"] = len(b)
        rows.append(("/".join(dict.fromkeys((rel.parts[0], path.stem))), sizes))
    rows.sort(key=lambda r: (-r[1].get("code", 0), r[0]))

    custom = sorted({col for _, sizes in rows for col in sizes} - {"code", "data", "file"})
    cols = ["code", "data", *custom, "file"]

    with open(csv_out, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["contract", *(f"{col}_bytes" for col in cols)])
        w.writerows([name, *(sizes.get(col, 0) for col in cols)] for name, sizes in rows)

    print(f"### {title}\n")
    print(f"| Contract | {' | '.join(cols)} |")
    print(f"|---|{'--:|' * len(cols)}")
    for name, sizes in rows:
        print(f"| `{name}` | {' | '.join(f'{sizes.get(col, 0):,}' for col in cols)} |")
    totals = (sum(sizes.get(col, 0) for _, sizes in rows) for col in cols)
    print(f"| **Total ({len(rows)})** | {' | '.join(f'**{t:,}**' for t in totals)} |")


if __name__ == "__main__":
    main()
