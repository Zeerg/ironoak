# C# Grammar

This standalone crate provides an initial C# grammar for the shared assembly
parser. It uses raw source bytes and keeps source spans. It does not preprocess,
rewrite, or execute source.

The implementation covers common compilation units, namespaces, using
directives, class-like declarations, type-level attributes, generic declarations,
fields, events, properties, methods, blocks, and precedence-tiered expressions.
It does not claim Tree-sitter parity. Important gaps include member attributes,
qualified type names, generic type arguments, positional records, LINQ, patterns,
directives, interpolation, and many other C# forms.

Run isolated tests with `cargo test --manifest-path grammars/csharp/Cargo.toml`.
