#!/usr/bin/env python


graph = {}

with open('input') as f:
    for line in f.readlines():
        parent, children = line.strip().split(': ')
        graph[parent] = children.split(' ')


print('digraph {')
print(f'svr [style=filled, fillcolor=lightgreen];')
print(f'dac [style=filled, fillcolor=lightblue];')
print(f'fft [style=filled, fillcolor=peachpuff];')
print(f'out [style=filled, fillcolor=lightpink];')

for parent, children in graph.items():
    for child in children:
        print(f'{parent} -> {child};')

print('}')
