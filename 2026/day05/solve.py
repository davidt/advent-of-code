#!/usr/bin/env python

import sys
from collections.abc import Callable, Sequence
from functools import partial


Num = tuple[str, ...]
Button = Callable[[Num], Num]


def read_buttons(input: str) -> Sequence[Button]:
    def _oct(input: Num) -> Num:
        n = int(''.join(input))
        return tuple(oct(n)[2:])

    def _bksp(input: Num) -> Num:
        if len(input) == 1:
            return ('0',)
        else:
            return input[:-1]

    def _mul(by: int, input: Num) -> Num:
        n = int(''.join(input))
        return tuple(f'{n * by}')

    def _div(by: int, input: Num) -> Num:
        n = int(''.join(input))
        return tuple(f'{n // by}')

    def _replace(fro: str, to: str, input: Num) -> Num:
        return tuple(
            to if n == fro else n
            for n in input
        )

    def _n(n: str, input: Num) -> Num:
        if input == ('0',):
            return (n,)
        else:
            return (*input, n)

    with open(input) as f:
        line = f.read().strip()

    fns = list[Button]()

    for part in line[1:-1].split('] ['):
        if part == 'oct':
            fns.append(_oct)
        elif part == 'bksp':
            fns.append(_bksp)
        elif part[0] == '*':
            fns.append(partial(_mul, int(part[1])))
        elif part[0] == '/':
            fns.append(partial(_div, int(part[1])))
        elif '->' in part:
            fns.append(partial(_replace, part[0], part[3]))
        else:
            fns.append(partial(_n, part))

    return fns


def part1(buttons: Sequence[Button]) -> int:
    def _walk(
        values: set[Num],
        buttons: Sequence[Button],
        steps: int,
    ) -> set[Num]:
        results = set[Num]()

        for button in buttons:
            for input in values:
                results.add(button(input))

        if steps > 1:
            results |= _walk(results, buttons, steps - 1)

        return results

    start = {('0',)}
    results = _walk(start, buttons, 3)

    return sum(
        int(''.join(n))
        for n in results
    )


def part2(buttons: Sequence[Button]) -> int:
    def _walk(
        values: set[Num],
        buttons: Sequence[Button],
    ) -> set[Num]:
        results = set[Num]()

        for button in buttons:
            for input in values:
                result = button(input)
                if len(result) <= 4:
                    results.add(result)

        if not results.issubset(values):
            results |= _walk(values | results, buttons)

        return values | results

    start = {('0',)}
    results = _walk(start, buttons)

    return sum(
        int(''.join(n))
        for n in results
    )


buttons = read_buttons(sys.argv[1] if len(sys.argv) == 2 else 'input')

print('Part 1:', part1(buttons))
print('Part 1:', part2(buttons))
