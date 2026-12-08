#!/usr/bin/env python

from __future__ import annotations

import functools
import re
import sys
from collections.abc import Callable

Coord = tuple[int, int]
Lookup = Callable[[], Coord]
instructions = dict[str, Lookup]()
input = sys.argv[1] if len(sys.argv) > 1 else 'input'

with open(input, encoding='ascii') as f:
    for line in f:
        var, rest = line.split(' is ')

        if m := re.match(r'at (?P<x>\d+),(?P<y>\d+)', rest):
            def _return(x: int, y: int) -> Coord:
                return (x, y)

            instructions[var] = functools.partial(
                _return,
                int(m['x']), int(m['y']))
        elif m := re.match(
                r'\+?(?P<dx>-?\d+),\+?(?P<dy>-?\d+) from (?P<source>\w+)',
                rest):

            def _offset(from_var: str, dx: int, dy: int) -> Coord:
                source = instructions[from_var]()
                return (source[0] + dx, source[1] + dy)

            instructions[var] = functools.partial(
                _offset,
                m['source'], int(m['dx']), int(m['dy']))
        elif m := re.match(
                r'between (?P<a>\w+) and (?P<b>\w+)',
                rest):
            def _between(a: str, b: str) -> Coord:
                a_coord = instructions[a]()
                b_coord = instructions[b]()

                return (
                    (a_coord[0] + b_coord[0]) // 2,
                    (a_coord[1] + b_coord[1]) // 2,
                )
            instructions[var] = functools.partial(_between, m['a'], m['b'])
        else:
            print(f'Failed to parse {line!r}')


part1 = instructions['SHOVEL']()
print('Part 1:', part1)
