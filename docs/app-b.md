# Appendix B. Building a small reasoning toolkit

## B.1 Separate representation from solving
A reusable library can stage parsing, normalization and decision. Give each stage a small contract that can be checked without invoking the complete pipeline.

## B.2 Choose tree or graph structure
Trees are straightforward when every occurrence has a single parent. Use a DAG if multiple occurrences can share an immutable subexpression.

### B.2.1 Attach information without changing semantics
Record spans, sorts or origin tags as payload. Exclude decorative metadata from semantic equality where appropriate, or identical formulas may fail to share nodes.

## B.3 Parse into a typed representation
Parsing recognizes syntactic structure; checking later catches undeclared symbols and bad sorts. Preserve source locations so errors explain the relevant occurrence.

### B.3.1 Account for the grammar
Give infix connectives explicit precedence and associativity, and give binders explicit scope. Prefer parameterized tests that distinguish a formula from a plausible misparse.

### B.3.2 Make the problem format explicit
A problem file should distinguish declarations, assumptions and the query. Validate where symbols can be declared and avoid silently filling in a missing sort.

### B.3.3 Track identity across names and scopes
Intern same-scope symbols so occurrence comparisons are cheap. Do not collapse same-spelled identifiers belonging to different scopes.

### B.3.4 Preserve structure after parsing
An AST should retain each connective's operands, binders and identifier identities. Pretty-printing can then round-trip modulo harmless formatting.

## B.4 Expose the SAT boundary
Separate Boolean clauses from symbol-origin maps so the SAT core need not understand terms. Keep the map to explain witnesses in source-level vocabulary.

### B.4.1 Generate CNF with auxiliary variables
Add clauses establishing a fresh representative for a subformula and assert the root representative. This avoids repeated distribution at the cost of extra variables.

### B.4.2 Translate the abstract Boolean shape
Give theory atoms Boolean representatives once and preserve their polarity at each occurrence. Supply reverse mapping from theory proxies to original atoms for the consistency check.

## B.5 Provide a lazy-procedure shell
Ask a SAT engine for a candidate, invoke a theory checker, then add a reason clause if inconsistent. Each conflict must exclude that candidate and must be valid in the theory; test these properties separately.

## Worked example
For `p ∧ (q ∨ r)`, name the disjunction t. Clauses `¬t∨q∨r`, `t∨¬q`, `t∨¬r`, plus units t and p, encode the original formula. Discard t when reporting the model.

## Questions and answers
**Why not report all SAT variables as input assignments?** Some are internal names introduced during encoding and were never part of the source vocabulary.
