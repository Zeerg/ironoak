# Go Syntax Subset

This grammar parses common Go source forms. It is a practical syntax subset, not a complete Go parser.

It covers package and import clauses; functions and methods; common declarations and types; blocks; assignments; expressions; calls; composite literals; conditionals; loops; switches; selects; and common channel operations.

The lexer inserts semicolons after tokens that can end a Go statement.
Line feeds in block comments also insert semicolons when required.
Newlines after operators and other non-ending tokens remain whitespace.
Explicit semicolons also work.
Declarations, fields, and interface methods require the normal Go separators.
Struct fields can embed named types, pointers, and qualified names.
Function types can omit results. Return lists can name their values.
Generic function, type, and alias declarations, nested/qualified type arguments, and interface type-set constraints are supported.
Multi-argument bracket expressions use an index-list node, as in Go's parser.
Single-argument brackets remain index expressions because syntax alone cannot distinguish indexing from instantiation.
Unicode identifiers (`\p{L}` / `\p{Nd}`), Go 1.13+ underscored and hex-float/imaginary numeric literals, Unicode/octal/hex rune escapes, 3-index slices, recursive channel types, optional 3-part `for` clauses, and explicit type conversions are supported deterministically in ABI2 LR(1) without ambiguity backtracking.
Directives and comments as separate tree nodes are outside this subset.
In `if`, `for`, and `switch` headers, named composite literals must be parenthesized.

Syntax acceptance does not check types, names, control-flow legality, or other language semantics.
