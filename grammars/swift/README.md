# `ironoak-swift`

**Swift** (`.swift`) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`) with nested `/* ... /* ... */ ... */` block comments, regular `"..."`, multiline `"""..."""`, and extended raw strings (`#"..."#`, `##"..."##`, `#"""..."""#`, `##"""..."""##`) with `\(expr)` / `\#(expr)` / `\##(expr)` interpolation, Swift 5.7+ bare `/.../` and `#/.../#` regex literals, hex floats (`0x1.fp+3`), backtick-escaped identifiers, `$0`/`$prop` variables, `#if`/`#available`/`#expect` compiler directives & macros, and zero LR(1) conflicts. Validated at **100.00% clean parse (937 / 937 files)** across `apple/swift-nio`, `vapor/vapor`, and `Alamofire/Alamofire` — surpassing `tree-sitter-swift` (84.53% on the same corpus).

## Usage

```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::swift());
let tree = parser.parse("public struct App { public func hi(_ s: String) -> String { \"Hi \\(s)\" } }\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

```sh
ironoak --language swift grammars/swift/corpus/valid.swift --stats
ironoak --language swift --query '(interpolation) @i' grammars/swift/corpus/valid.swift

# Dynamic extension
cargo build -p ironoak-swift-extension --release
ironoak --grammar ./target/release/libironoak_swift_extension.dylib grammars/swift/corpus/valid.swift
```
