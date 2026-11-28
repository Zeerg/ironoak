# C++ grammar subset

This crate provides an Ironoak grammar for a limited set of C++ syntax. It is not at Tree-sitter C++ parity.

It builds structured trees for namespaces, using declarations, class and struct definitions, base clauses, access labels, primitive-type declarations, pointers, arrays, function declarations and definitions, and template declarations with type parameters. It classifies class names and template type parameters for type uses.

Function bodies retain blocks, local declarations, expression statements, returns, if/else, while, for, switch/case, break, and continue statements. The grammar structures precedence-ordered expressions, calls, member access, subscripts, literals, and lambda captures, parameters, and bodies. Class members include fields, constructors, destructors, and basic overloaded operators. Include and pragma directives have structured nodes.

The grammar accepts ASCII identifiers and decimal integer literals. It skips C++ line and block comments. Parser tests check source preservation, node names, malformed input, grammar-image loading, and incremental reparse.

Important limits remain. It does not cover template expressions, qualified type names, type aliases, casts, initializer lists, raw and prefixed literals, or most preprocessing directives. It also lacks many declaration specifiers, operators, statements, attributes, and C++ language features. It does not load headers, expand includes, or execute macros.

No Tree-sitter parity result has been measured for this crate. The current passing tests cover only the syntax families listed above.
