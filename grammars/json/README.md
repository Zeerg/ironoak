# `ironoak-json`

Declarative RFC 8259 JSON grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 1** (`Grammar`) — pure canonical LR(1) and a minimal 53-state byte DFA — making it Ironoak's default CLI grammar and reference baseline for ABI 1 extensions.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 1 (`Grammar`, pure byte DFA + LR(1)) |
| **Tables** | 21 symbols (14 terminals, 7 nonterminals) · 57 LR states · 17 productions · 53 DFA states |
| **Image Size** | `4.3 KB` compressed (`IRONOAK2`) / `58.4 KB` raw |
| **Suite Coverage** | **185 / 185** valid `JSONTestSuite` files clean (100%); rejects control bytes, trailing commas, and malformed escapes |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::json());
let tree = parser.parse(r#"{"engine": "ironoak", "allocs": 0}"#)?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
# JSON is the default CLI language
ironoak examples/sample.json --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-json-extension --release
ironoak --grammar ./target/release/libironoak_json_extension.dylib examples/sample.json
```

## Supported Syntax
- RFC 8259 JSON values: objects `{ "key": value }`, arrays `[...]`, double-quoted strings, numbers (optional `-`, integer, fraction, exponent), `true`, `false`, and `null`.
- Exact string escape validation (`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, and 4-hex-digit `\uXXXX`).
- Named syntax nodes: `document` (root), `object`, `pair`, `array`, `value`, `string`, `number`, `true`, `false`, `null`. Punctuation tokens are anonymous.

## Known Boundaries
- Strict RFC 8259 JSON only (rejects JSON5/JSONC comments, trailing commas, single-quoted strings, leading zeros, and unescaped ASCII control bytes `0x00..=0x1F`).
- Syntax-only parser: validates UTF-8 via the host and escape syntax in the DFA without unescaping strings or decoding numeric values to IEEE 754 floats.

## Tests
- Validated against the pinned `nst/JSONTestSuite` (`test_parsing`).
- Run tests:
  ```sh
  cargo test -p ironoak-json
  cargo test -p ironoak --test coverage_json --test runtime
  ```
