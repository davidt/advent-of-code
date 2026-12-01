#!/usr/bin/env python

import sys
from collections import defaultdict
from functools import reduce


id_map = defaultdict[int, int](lambda: 0)

with open(sys.argv[1] if len(sys.argv) > 1 else 'input') as f:
    for line in f:
        id = int(line)
        id_map[id] += 1

in_order = sorted(id_map.items(), key=lambda item: item[1], reverse=True)

most_common = (n for n, _count in in_order[:3])
least_common = (n for n, _count in in_order[-3:])

print('Part 1: ', reduce(lambda x, y: x * y, most_common))
print('Part 2: ', reduce(lambda x, y: x * y, least_common))
