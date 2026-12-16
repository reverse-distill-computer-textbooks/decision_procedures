# Start here

A decision procedure is only as useful as its contract. Ask which formulas it accepts, what interpretation it assumes, and what artifact makes its answer checkable. A procedure can be complete for one fragment yet incomplete for a closely related fragment.

![Choose a theory, apply its solver, then verify the result](../assets/decision.svg)

## Pick a route

- **How solvers work:** Read [propositional algorithms](02.md), [uninterpreted functions](03.md), and [equality solvers](04.md).
- **How to choose a model:** Compare [linear arithmetic](05.md), [fixed-width arithmetic](06.md), and [arrays](07.md). A mathematical integer does not wrap at the word boundary.
- **How to combine techniques:** Read [quantifiers](09.md), [theory combination](10.md), and [Boolean encodings](11.md). A solver for individual conjunctions does not by itself handle arbitrary Boolean structure.

## Difference logic lab

Run the [Python implementation](../examples/difference_logic.py) or [Rust implementation](../examples/difference_logic.rs). A paper workflow requires sorting before filing, and filing before review. Encode time differences as directed weighted edges. A consistent set yields a schedule; a negative cycle makes the constraints impossible. See [the lab commands and oracle bound](../labs/README.md).

## Edition map

This follows the [2008 first edition](https://link.springer.com/book/10.1007/978-3-540-74105-3) rather than the revised edition. Use [the first-edition contents](https://link.springer.com/content/pdf/bfm:978-3-540-74105-3/1) for section numbers; study prompts are not copies of the textbook exercises.
