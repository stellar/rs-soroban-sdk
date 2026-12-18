#!/usr/bin/env python3
"""Report the sizes of the contract Wasm files in a directory.

Usage: wasm-sizes.py <title> <dir> <csv-out>

Finds every Soroban contract .wasm under <dir>, skipping cargo's deps/
duplicates and any Wasm that is not a contract (has no contractenvmetav0
section). Each is named <top-level directory under <dir>>/<file name>. Prints
a markdown table to stdout, sorted by code section size, and writes the same
numbers to <csv-out>.

The code and data columns are the payload sizes of the Wasm code and data
sections, matching the sizes printed by `wasm-objdump -h`.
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
        secs = list(sections(b))
        if not any(name == "contractenvmetav0" for _, _, name in secs):
            continue
        code = sum(size for id, size, _ in secs if id == CODE)
        data = sum(size for id, size, _ in secs if id == DATA)
        rows.append(("/".join(dict.fromkeys((rel.parts[0], path.stem))), code, data, len(b)))
    rows.sort(key=lambda r: (-r[1], r[0]))

    with open(csv_out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["contract", "code_bytes", "data_bytes", "file_bytes"])
        w.writerows(rows)

    print(f"### {title}\n")
    print("| Contract | Code | Data | File |")
    print("|---|--:|--:|--:|")
    for name, code, data, size in rows:
        print(f"| `{name}` | {code:,} | {data:,} | {size:,} |")
    totals = [sum(r[i] for r in rows) for i in (1, 2, 3)]
    print(f"| **Total ({len(rows)})** | **{totals[0]:,}** | **{totals[1]:,}** | **{totals[2]:,}** |")


if __name__ == "__main__":
    main()
