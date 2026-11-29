# `ironoak-hcl`

Declarative **HCL 2.0** (HashiCorp Configuration Language — Terraform, OpenTofu, Packer, Nomad, Vault) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 7 lexer modes) with zero LR(1) conflicts to handle line-delimited bodies/objects, newline-free `(...)`/`[...]`/`${...}` expressions, nested `"..."` template interpolations and directives, and dynamic captured heredocs (`<<EOF` / `<<-EOF`).

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::hcl());
let tree = parser.parse("resource \"aws_vpc\" \"main\" {\n  cidr_block = \"10.0.0.0/16\"\n}\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language hcl grammars/hcl/corpus/valid.hcl --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-hcl-extension --release
ironoak --grammar ./target/release/libironoak_hcl_extension.dylib grammars/hcl/corpus/valid.hcl
```

## Supported Syntax
- **Structure:** Top-level bodies, attributes (`ident = expr`), labeled and unlabeled nested blocks (including one-line blocks and `dynamic` blocks), hyphenated identifiers (`my-vpc-id`), `#` / `//` / `/* ... */` comments.
- **Expressions:** Full HCL2 precedence (`? :`, `||`, `&&`, `==`/`!=`, `<`/`<=`/`>`/`>=`, `+`/`-`, `*`/`/`/`%`, unary `-`/`!`), parenthesized multi-line expressions, literals (`numeric_lit`, `bool_lit`, `null_lit`).
- **Collections & Comprehensions:** Tuples `[ ... ]`, objects `{ k = v }` / `{ k : v }` (bare, quoted, template, and `(expr)` keys; comma or newline separators), `for` tuple expressions (`[for k, v in xs : expr if cond]`), and `for` object expressions (`{ for k, v in m : k => v... if cond }`).
- **Traversal & Calls:** Attribute access `.attr`, legacy numeric `.0` index, bracket index `[expr]`, attribute splat `.*`, full splat `[*]`, function calls with `...` expansion, and Terraform 1.8+ `provider::ns::fn(...)` namespaced calls.
- **Templates & Heredocs:** Quoted templates `"..."`, standard `<<EOF` and indented `<<-EOF` heredocs (any valid identifier), nested `${...}` / `${~ ... ~}` interpolations, and `%{ if ... }...%{ else }...%{ endif }` / `%{ for ... }...%{ endfor }` directives with `~` whitespace trimming.

## Known Boundaries
- Syntax-only parser: does not evaluate Terraform/HCL semantics, duplicate attribute keys, or type constraints.
- Indented heredocs (`<<-EOF`) validate uniform closing indentation via Ironoak's ABI 2 `CAPTURE_VALIDATE_INDENT` rule (body lines must be indented at least as deeply as the closing marker).

## Corpus & Tests
- `corpus/valid.hcl`: representative Terraform / HCL 2.0 corpus.
- Run tests:
  ```sh
  cargo test -p ironoak-hcl
  cargo test -p ironoak --test coverage_hcl
  ```
