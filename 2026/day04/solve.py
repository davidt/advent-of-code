#!/usr/bin/env python

import sys
from collections.abc import Sequence
from itertools import batched


Instructions = Sequence[str]


def check(
    parts: Sequence[Instructions],
    n_cols: int,
) -> bool:
    n_rows = len(parts)

    for i in range(n_cols):
        col = set([parts[j][i] for j in range(n_rows)])

        if (l := len(col)) > 2 or (l == 2 and '?' not in col):
            return False

    return True


def min_instructions(barcode: Instructions) -> int:
    for i in range(1, len(barcode) + 1):
        parts = list(batched(barcode, i))

        if (last_len := len(parts[-1])) < i:
            parts[-1] += tuple(['?'] * (i - last_len))

        if check(parts, i):
            return i


if len(sys.argv) > 1:
    barcodes = [sys.argv[1]]
else:
    with open('input') as f:
        barcodes = f.read().strip().splitlines()

part1 = sum(min_instructions(bc) for bc in barcodes)
print('Part 1:', part1)

part2 = min_instructions(''.join(barcodes))
print('Part 2:', part2)
