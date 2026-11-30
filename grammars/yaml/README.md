# `ironoak-yaml`

**YAML 1.2** (`.yml` / `.yaml`) grammar tables with native **GitHub Actions** `${{ ... }}` expression ASTs and **GitLab CI** extensions (`!reference`, anchors/aliases, merge keys, hidden templates) for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 8 lexer modes) with zero LR(1) conflicts and full incremental token-cache reuse. Validated at **100% clean parse (690 / 690 files)** across real-world GitHub Actions workflows (462 files) and GitLab CI pipelines/templates (228 files).

## Usage

### Rust API
```rust
use ironoak::{Language, Parser, Query};

let mut parser = Parser::new(Language::yaml());
let tree = parser.parse("jobs:\n  build:\n    if: ${{ github.ref == 'refs/heads/main' }}\n")?;
assert!(!tree.root().has_error());

let query = Query::new(Language::yaml(), "(gha_expression) @expr")?;
assert_eq!(tree.query(&query).len(), 1);
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language yaml .github/workflows/ci.yml --stats
ironoak --language yaml --query '(gha_expression) @expr' .github/workflows/ci.yml
ironoak --language yaml --query '(call_expression) @call' .github/workflows/ci.yml

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-yaml-extension --release
ironoak --grammar ./target/release/libironoak_yaml_extension.dylib grammars/yaml/corpus/valid.yml
```

## Supported Syntax
- **YAML 1.2 Core:** Block mappings and sequences, explicit `?` keys, flow sequences (`[...]`) and mappings (`{...}`) with optional trailing commas and JSON compatibility, single- and double-quoted multiline scalars with YAML `''` and `\` escapes, literal (`|`, `|-`, `|+`, `|2`) and folded (`>`, `>-`, `>+`) block scalars, directives (`%YAML`, `%TAG`), multi-document streams (`---` / `...`), UTF-8 BOM, and YAML 1.2 Section 6.6 whitespace-delimited comments.
- **GitHub Actions:** First-class `${{ ... }}` expression ASTs anywhere in plain scalars, quoted scalars, flow collections, and `run: |` / `script: |` block scalars — including `||`, `&&`, `==`, `!=`, `<`, `<=`, `>`, `>=`, unary `!`/`-`, function calls (`hashFiles`, `contains`, `format`, `fromJSON`, `toJSON`, `always`, `cancelled`, ...), member access (`.prop`), object-filter wildcards (`needs.*.result`), index access (`matrix['os']`), and hyphenated identifiers (`inputs.dry-run`, `needs.build-linux.outputs.tag`).
- **GitLab CI:** `!reference [.template, key]` tags, `&anchor` / `*alias` references, `<<: *base` merge keys, hidden `.template:` jobs, colon-delimited job names (`build:linux:arm64:`), `include:`, `extends:`, `rules:`, and `script:` / `before_script:` / `after_script:` blocks.
- **Semantic IR (`crates/ir`):** Column-aware lowering maps jobs/templates to `SymbolKind::Block`, `uses:` / `include:` / `extends:` / `!reference` to `ImportKind::Include`, `run:` / `script:` / `${{ fn(...) }}` / `!reference` to `CallSite`, and key-value pairs to `Binding`.

## Corpus & Tests
- `corpus/valid.yml`: combined GitHub Actions + GitLab CI fixture.
- Run tests (including dogfooding Ironoak's own `.github/workflows/*.yml`):
  ```sh
  cargo test -p ironoak-yaml
  cargo test -p ironoak --test coverage_yaml
  ```
