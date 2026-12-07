#!/usr/bin/env python

from __future__ import annotations

import math
import sys
from collections import defaultdict
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Mapping, Sequence


def read_input(
    input: str,
) -> tuple[
    Mapping[int, Sequence[int]],
    Mapping[int, Sequence[int]],
]:
    connections = defaultdict[int, list[int]](list)

    with open(input) as f:
        for line in f:
            a, rest = line.split('-')
            ai = int(a)

            for b in rest.split(','):
                bi = int(b)
                connections[ai].append(bi)
                connections[bi].append(ai)

    by_counts = defaultdict[int, list[int]](list)

    for node, adjacent in connections.items():
        by_counts[len(adjacent)].append(node)

    return connections, by_counts


manual, by_counts = read_input(sys.argv[1] if len(sys.argv) == 2 else 'input')


def part1():
    # Search through the graph until there's one node that hasn't been visited.
    corners = by_counts[2]
    unseen = set(manual) - set(corners)
    frontier = set(corners)
    seen = set(corners)

    while len(unseen) > 1:
        next_nodes = {
            node
            for source in frontier
            for node in manual[source]
            if node not in seen
        }

        unseen -= next_nodes
        frontier = next_nodes

    return next(iter(unseen))


print('Part 1:', part1())


Coordinate = tuple[int, int]

def dist(a: Coordinate, b: Coordinate) -> Coordinate:
    return (a[0] - b[0], a[1] - b[1])


class Grid:
    _dims: int
    _grid: dict[Coordinate, int]
    _locations: dict[int, Coordinate]

    def __init__(
        self,
        manual: Mapping[int, Sequence[int]],
        by_counts: Mapping[int, Sequence[int]],
    ) -> None:
        self._dims = math.floor(math.sqrt(len(manual)))
        self._grid = {}
        self._locations = {}

        remaining_corners = set(by_counts[2])
        remaining_edges = set(by_counts[3])
        remaining_centers = set(by_counts[4])

        def _find_adjacent_corner(node: int) -> int | None:
            if adj := next(
                filter(lambda x: x in remaining_corners, manual[node]),
                None):
                remaining_corners.remove(adj)

            return adj

        def _find_adjacent_edge(node: int) -> int | None:
            if adj := next(
                filter(lambda x: x in remaining_edges, manual[node]),
                None):
                remaining_edges.remove(adj)

            return adj

        current = remaining_corners.pop()
        pos: Coordinate = (0, 0)
        self._grid[pos] = current
        self._locations[current] = pos

        # Fill the edges
        for move in [
            (0, 1),
            (1, 0),
            (0, -1),
            (-1, 0),
        ]:
            while True:
                if next_node := _find_adjacent_edge(current):
                    pos = (pos[0] + move[0], pos[1] + move[1])
                    self._grid[pos] = next_node
                    self._locations[next_node] = pos
                    current = next_node
                elif next_node := _find_adjacent_corner(current):
                    pos = (pos[0] + move[0], pos[1] + move[1])
                    self._grid[pos] = next_node
                    self._locations[next_node] = pos
                    current = next_node
                    break
                else:
                    break

        # Fill in the center
        for x in range(1, self._dims - 1):
            for y in range(1, self._dims - 1):
                adj1 = self._grid[(x, y - 1)]
                adj2 = self._grid[(x - 1, y)]

                neighbors = (
                    set(manual[adj1]) &
                    set(manual[adj2]) &
                    remaining_centers
                )
                node = next(iter(neighbors))
                self._grid[(x, y)] = node
                self._locations[node] = (x, y)
                remaining_centers.remove(node)

    def __str__(self) -> str:
        result = list[str]()

        for i in range(self._dims):
            line = list[str]()
            for j in range(self._dims):
                n = self._grid.get((i, j))
                line.append(f'{n:4}' if n is not None else ' ')

            result.append('--'.join(line))

            if i + 1 < self._dims:
                result.append('  '.join([' |  '] * self._dims))

        return '\n'.join(result)

    def show_alignment(self) -> None:
        flipped = {
            node: (pos[0], -pos[1])
            for node, pos in self._locations.items()
        }

        target1 = (47, 30)

        l = flipped[2026]
        d = dist(target1, flipped[1])
        print('Part 2', (l[0] + d[0], l[1] + d[1]))

g = Grid(manual, by_counts)
g.show_alignment()
