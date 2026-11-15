# C Grammar Subset

This grammar recognizes common C11 translation units as a practical subset. It
covers basic and qualified types, structs, unions, enums, function declarations
and definitions, function-pointer declarators, ordinary and flexible arrays,
scalar and aggregate initialization with field and array designators,
comma-separated declarations, integer, decimal, and hexadecimal floating literals,
prefixed character and string literals, common escapes, expressions, control flow, comments, simple
include and define directives, structured `#error` messages, conditional
directives (`#if defined`, `#ifdef`, `#ifndef`, `#elif`, `#else`, `#endif`),
`#undef`, and simple pragmas. Tested
forms include `for (;;)` clauses and anonymous struct and enum typedef
declarations, local anonymous and named struct definitions, `goto` and labels,
and `do` loops with non-compound bodies.
Block-scope prototypes and mixed function/object declaration lists are supported.
Struct fields can contain anonymous enum definitions.
Pragmas retain complete preprocessing-token argument lists.

## Declared Names

ABI3 metadata classifies names from declarations in the parsed source.
The shared assembly parser applies bindings, shadowing, and scope restoration.
It does not guess types from capitalization or standard-type spellings.
Typedef casts and grouped expressions use the declared-name context.

Native Clang AST checks cover 19 cast and scope cases. They include lowercase
aliases, parameters, prototypes, local typedefs, initialization, enumerators,
array and function suffixes, blocks, loops, and switch statements.
`size_t` and `bool` are ordinary identifiers until declared. `_Bool` is a C11
keyword. Tags, fields, and labels do not mask typedefs.

Declarators bind after their complete suffixes, before an initializer.
Tests check complete tree links, exact source spans, precompiled images, and
fresh/reparse node-array equality.

## Preprocessing

Directive syntax includes horizontal space after `#` and directives within
blocks and aggregate fields. Replacement lists and `#error` messages contain
individual preprocessing tokens with exact source spans. They are not opaque
expression tokens. Macro signatures remain token sequences; whitespace
adjacency does not select a function-like macro AST.

The grammar does not expand macros, evaluate branches, load headers, or rewrite
source. It recognizes backslash-newline continuation while parsing a directive.
Both conditional branches remain in the CST. Their type bindings can therefore
differ from the branch selected by a compiler.

An included header does not make unseen typedefs available. Tests keep
header-only types and declaration macros as explicit unsupported cases.
Ordinary function calls do not accept type arguments as a macro fallback.
The smoke fixture supplies real `size_t` and `uint8_t` typedef declarations.

## Limits

Declarators use a practical subset. Nested function pointers, abstract
declarators, some qualified parameter-array forms, bit-field variants, and some
declaration specifiers are not complete. Hexadecimal floating constants and
`\\u` / `\\U` escapes in literals are supported. Universal character names in
identifiers and some less common literal forms are not complete. Literal grammar
does not validate semantic constraints. Use a C compiler to validate types and
constraints. GNU statement expressions and range initializers are extensions,
not strict C11 syntax. Recursive array suffixes, chained designators, nested
initializers, and C11 `_Generic` selections are supported.

## Measured Coverage

The current ABI3 image is `7697d1468d05ba9e`. Complete scans report:

| Corpus | Clean Files | Clean Bytes |
| --- | --- | --- |
| C Test Suite | 194 / 220 | 75,505 / 99,776 |
| cJSON, including headers | 47 / 99 | 56,754 / 726,606 |

Tracked reports are `dataset/coverage/c-testsuite.tsv` and `dataset/coverage/c-all.tsv`.
All clean parses pass complete-tree checks. Both scans report zero runtime failures.
CI protects every previously clean file and its byte count.
The cJSON selection includes all `.c` and `.h` files, not only translation units.
Source pins and reproduction commands are in `tools/GRAMMAR_COVERAGE.md` and `dataset/README.md`.

The cJSON project does not parse as a whole. External header types, macro
expansion, compiler attributes, and `_Pragma` expressions remain limits.

The separate `artifacts/coverage-c-testsuite` corpus contains 220 positive
single-file cases. Native Clang accepts all 220 files (99,776 bytes) with
`-std=c11 -Wno-error=implicit-function-declaration -fsyntax-only`. Its report is
`artifacts/coverage-c-testsuite-native.tsv`. The current grammar has 26 syntax
failures in that complete corpus. The initial scan accepted 120 files and
25,508 bytes. The pre-ABI3 snapshot accepted 160 files and 48,633 bytes.

Clean counts measure raw-source syntax acceptance. They do not prove general
expanded-C AST equivalence or full C and cJSON support.
