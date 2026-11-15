# TOML Grammar

This grammar targets TOML 1.0 syntax. It builds structural syntax trees for
documents, tables, key-value pairs, arrays, inline tables, strings, and scalar
values. Lexer modes separate key tokens from value tokens. This keeps numeric
and date-like bare keys distinct from scalar values.

The grammar checks syntax only. It does not check duplicate keys, table
redefinitions, key conflicts, or other value-level rules required by TOML
semantics. A syntax tree without errors does not mean a document has valid
TOML data semantics.

The grammar does not cover every TOML 1.0 rule. It does not validate Unicode
escape scalar ranges or calendar date bounds. Its byte-based lexer also cannot
validate all Unicode control-character rules. Use a TOML 1.0 implementation
for full validation and data loading.
