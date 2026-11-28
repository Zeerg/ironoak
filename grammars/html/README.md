# `ironoak-html`

Declarative HTML5 grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 8 lexer modes) to separate document text, tag names, tag attributes, attribute values, and `<script>` / `<style>` raw-text bodies natively in the assembly mode engine.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 2 (`ModeGrammar`, 8 lexer modes) |
| **Tables** | 39 symbols (21 terminals, 18 nonterminals) · 62 LR states · 40 productions · 1,184 DFA states |
| **Image Size** | `198.4 KB` compressed (`IRONOAK2`) / `1.2 MB` raw |
| **Corpus Parity** | **94 / 116** clean (81% vs Tree-sitter 93/116; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **316.0 MiB/s** full parse (**8.5x** vs Tree-sitter) · `8.2 µs` `edit_end` |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::html());
let tree = parser.parse("<!doctype html><html><body><h1>Ironoak</h1></body></html>")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language html grammars/html/corpus/valid.html --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-html-extension --release
ironoak --grammar ./target/release/libironoak_html_extension.dylib grammars/html/corpus/valid.html
```

## Supported Syntax
- `<!doctype ...>` declarations, HTML comments `<!-- ... -->`, text nodes, and character/entity references.
- Standard paired elements, HTML5 void elements (`meta`, `link`, `img`, `br`, `hr`, `input`, `area`, `base`, `col`, `embed`, `param`, `source`, `track`, `wbr`), and self-closing `/>` tags.
- Boolean attributes, unquoted attribute values, and single- or double-quoted attribute values.
- Raw-text `<script>...</script>` and `<style>...</style>` elements with dedicated closing-tag modes.

## Known Boundaries
- Does not implement full WHATWG HTML5 implicit tag-omission / foster-parenting adoption-agency algorithms (unclosed non-void tags or mismatched closing tags report syntax diagnostics and recover).
- `<script>` and `<style>` contents are captured as raw text nodes rather than nested JS/CSS sub-parses.

## Corpus & Tests
- `corpus/valid.html`: representative HTML5 document fixtures.
- Pinned benchmarks cover `bootstrap` visual/test pages and upstream Tree-sitter HTML fixtures.
- Run tests:
  ```sh
  cargo test -p ironoak --test coverage_html
  ```
