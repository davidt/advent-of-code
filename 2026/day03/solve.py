#!/usr/bin/env python

import sys


with open(sys.argv[1] if len(sys.argv) > 1 else 'input') as f:
    map = [
        [ c == '#' for c in line ]
        for line in f.read().strip().splitlines()
    ]

s = len(map)

part1 = sum(
    (
        map[y    ][x    ] and
        map[y    ][x + i] and
        map[y + i][x + i] and
        map[y + i][x    ]
    )
    for y in range(s - 1)
    for x in range(s - 1)
    for i in range(1, s - max(y, x))
)
print('Part 1:', part1)


part2 = sum(
    (
        map[y        ][x     + j] and
        map[y     + j][x + i    ] and
        map[y + i    ][x + i - j] and
        map[y + i - j][x        ]
    )
    for y in range(s - 1)
    for x in range(s - 1)
    for i in range(1, s - max(y, x))
    for j in range(i)
)
print('Part 2:', part2)
