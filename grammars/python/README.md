# Python grammar subset

This crate builds canonical LR(1) tables for a practical Python syntax subset.
The shared assembly runtime supplies indentation tokens and source byte spans.
The grammar accepts common function and class definitions, decorators, async
definitions and loops, control flow, dotted and relative imports, assignments,
calls, attribute and index expressions, slices, list/dict/set literals, basic
comprehensions, variadic parameters and call arguments, multi-item and
parenthesized imports with trailing commas, parenthesized defaults, two-name
tuple assignments and tuple values, and union annotations.
Comprehensions and loops support comma-separated targets and nested clauses.
Generator expressions and zero-argument and single-argument lambdas are supported.
Dictionary literals support `**` mapping unpacking.
Annotated assignments can omit an initializer. They support identifiers, attributes,
indices, and slices. Extended slices include bounds and step expressions.
Common arithmetic and comparisons are supported. Raise-from statements,
multiline triple-quoted strings, and one-line `pass` or ellipsis suites are
supported. Formatted strings support single- and double-quoted `f`/`F` forms,
escaped braces, and expression fields with nested brace expressions. Field
expressions remain named AST children. Adjacent text and formatted strings can mix.
Function parameters and return values
can have annotations. Numeric tokens include decimal, exponent, hexadecimal,
octal, and binary forms with underscore separators. Subscripts accept tuple lists.
Strings support single, double, and triple quotes, plus `b`, `r`, and `u` prefixes.
Raw byte strings support both `rb` and `br` prefixes. Other escapes remain limited.

Python AST checks and deterministic grammar tests cover the listed forms.
This is not a complete Python grammar. Known gaps include f-string format
specifications, triple-quoted f-strings, general tuple unpacking, some escape forms,
starred unpacking, complete Python operator precedence and bitwise operators,
general lambda parameter lists, set unpacking, match statements,
semicolon-separated simple statements, and
Unicode identifiers. Do not use this grammar as a complete Python validator.
