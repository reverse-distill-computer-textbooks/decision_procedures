# Appendix A. Exchanging solver inputs

SMT-LIB describes typed formulas, logic fragments and solver commands in a portable representation. Its conventions have evolved since 2008: use the book for historical context and explicitly pin a current standard version when reproducing a modern experiment. To compare tools, capture the logic, declarations, assertions and query sequence, not just their answer.

## Worked example
The QF_LRA assertions `(<= x 1)` and `(>= x 2)` for a declared Real x are jointly inconsistent. Changing the upper bound to 2 yields a satisfying value of 2.

## Questions and answers
**Does an unsupported logic make a formula unsatisfiable?** No. Rejection or unknown is not a logical judgment.
