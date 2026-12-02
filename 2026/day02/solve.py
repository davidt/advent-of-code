#!/usr/bin/env python

import sys
from functools import cmp_to_key
from itertools import pairwise
from typing import Final


waypoints: Final[str] = 'roygbv'
longest_step_order: Final[str] = 'rvbgyo'


increments = dict[tuple[str, str], int]()
slice = list(waypoints * 2)

for i in range(len(waypoints)):
    start = slice[i]

    for end in waypoints:
        j = slice.index(end, i + 1)

        increments[(start, end)] = j - i


if len(sys.argv) > 1:
    program = sys.argv[1]
else:
    with open('input') as f:
        program = f.read().strip()

program = 'r' + program  # always start at 'r'

part1 = sum(increments[step] for step in pairwise(program))
print('Part 1:', part1)

rearranged = sorted(program, key=lambda c: longest_step_order.index(c))
part2 = sum(increments[step] for step in pairwise(rearranged))
print('Part 2:', part2)
