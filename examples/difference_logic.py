"""Solve a small conjunction of integer differences x[v] - x[u] <= w."""
from itertools import product
import sys


def solve(n, edges):
    x = [0] * n  # Distances from an implicit source with zero-cost edges.
    for _ in range(n):
        changed = False
        for u, v, w in edges:
            if x[v] > x[u] + w:
                x[v] = x[u] + w
                changed = True
        if not changed:
            return x
    return None if n else x


def valid(edges, x):
    return all(x[v] - x[u] <= w for u, v, w in edges)


def test():
    pairs = [(u, v) for u in range(3) for v in range(3) if u != v]
    for weights in product((None, -1, 0, 1), repeat=6):
        edges = [(u, v, w) for (u, v), w in zip(pairs, weights) if w is not None]
        x = solve(3, edges)
        # A feasible graph has no negative cycles. Shortest paths can be
        # simple, and after the source their at most two edges cost >= -1.
        # The direct zero edge bounds every shortest distance above by zero.
        oracle = any(valid(edges, q) for q in product(range(-2, 1), repeat=3))
        assert (x is not None) == oracle
        assert x is None or valid(edges, x)
    assert solve(1, [(0, 0, -1)]) is None
    assert solve(0, []) == []
    print("4096 graphs checked against bounded enumeration")


def demo():
    # Sort before filing and file before review; at least one slot each.
    edges = [(1, 0, -1), (2, 1, -1)]
    x = solve(3, edges)
    assert x is not None
    slots = [v - min(x) for v in x]
    assert valid(edges, slots)
    print("sort file review:", *slots)
    assert solve(3, edges + [(0, 2, 1)]) is None
    print("one-slot deadline: infeasible")


if __name__ == "__main__":
    test() if sys.argv[1:] == ["--test"] else demo()
