# Lab: Check a set of difference constraints

Write every constraint as `x_v - x_u <= w`. Assign an edge from `u` to `v` with weight `w`. A cycle of negative total weight implies `0 < 0` when you sum its inequality bounds. Conversely, if there is no negative cycle, shortest-path distances from a new source with zero-weight outgoing edges give feasible values. Initializing distances to zero implements this extra source without storing it.

```sh
python3 examples/difference_logic.py
python3 examples/difference_logic.py --test
rustc --edition=2021 -D warnings examples/difference_logic.rs -o /tmp/difference
/tmp/difference
/tmp/difference --test
```

The oracle independently enumerates a finite integer cube. In each of the 4,096 test graphs there are three original vertices and six possible directed non-self edges, each absent or of weight −1, 0, or 1. In a graph without negative cycles, a shortest path can be chosen simple. After its zero-weight source edge it has at most two original edges. Every distance from the source is therefore between −2 and 0, which makes the oracle complete for these fixtures. The test harness checks every witness against the original input constraints. This is not an oracle bound for arbitrary linear arithmetic.

**Try it:** Require a full slot between each pair of adjacent tasks. Explain why asking review to start less than two slots after sorting is infeasible in the demonstration’s start-time model.
