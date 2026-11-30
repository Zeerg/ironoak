# `ironoak-kotlin`

**Kotlin** (`.kt`, `.kts`) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`) with nested `/* ... /* ... */ ... */` block comments, regular `"..."`, raw multiline `"""..."""`, and Kotlin 2.1 multi-dollar (`$$"..."`, `$$$"""..."""`) string templates (`$ident`, `${expr}`, `$${expr}`), UTF-8 character literals, backtick-escaped identifiers, `::class` literals, and zero LR(1) conflicts. Validated at **100.00% clean parse (4,340 / 4,340 files)** across `ktorio/ktor`, `square/okhttp`, and `Kotlin/kotlinx.coroutines` — surpassing `tree-sitter-kotlin-ng` (97.44% on the same corpus).

## Usage

```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::kotlin());
let tree = parser.parse("package demo\nfun greet(name: String) = \"Hi, $name\"\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

```sh
ironoak --language kotlin grammars/kotlin/corpus/valid.kt --stats
ironoak --language kotlin --query '(interpolation) @i' grammars/kotlin/corpus/valid.kt

# Dynamic extension
cargo build -p ironoak-kotlin-extension --release
ironoak --grammar ./target/release/libironoak_kotlin_extension.dylib grammars/kotlin/corpus/valid.kt
```
