# `ironoak-java`

Declarative Java (Java 8–21) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 4** (`AmbiguityGrammar`) with in-place ambiguity checkpoint rollback to handle Java's generic `<T>` vs relational `<` expressions, lambda parameters vs parenthesized expressions, and type casts cleanly in assembly.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 4 (`AmbiguityGrammar`, in-place checkpoint rollback) |
| **Tables** | 289 symbols (126 terminals, 163 nonterminals) · 1,295 LR states · 672 productions · 523 DFA states |
| **Image Size** | `251.4 KB` compressed (`IRONOAK2`) / `3.3 MB` raw |
| **Corpus Parity** | **471 / 471** clean (100%, matching Tree-sitter 471/471; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **134.6 MiB/s** full parse (**4.7x** vs Tree-sitter) · `32.0 µs` `edit_end` (**1.2x** vs Tree-sitter) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::java());
let tree = parser.parse("package demo;\npublic record User(String name) {}\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI
```sh
ironoak --language java path/to/Main.java --stats
```

## Supported Syntax
- `package`, `import` (including `import static` and wildcard `*`), and JPMS `module-info.java` declarations.
- `class`, `interface`, `enum`, `record`, and `@interface` annotation type declarations with `sealed`/`non-sealed`/`permits`, generics (wildcards `? extends`/`? super`, intersection bounds), annotations, constructors, static/instance initializers, compact record constructors, and varargs.
- Statements & expressions: lambdas (`x -> ...`, `(a, b) -> { ... }`), method references (`Foo::bar`, `T[]::new`), `switch` statements and arrow `switch` expressions with `yield`, `instanceof` pattern matching, `try`-with-resources, multi-catch, labeled loops, synchronized blocks, `assert`, and text blocks (`"""..."""`).

## Known Boundaries
- Syntax-only parser: does not resolve classpath types, generics erasure, or checked exceptions.
- Identifiers focus on standard ASCII + Java identifier rules; Unicode escape preprocessing (`\uXXXX` outside strings) is not rewritten before lexing.

## Tests
- Verified against real-world Java repositories (including `junit4`) and upstream Tree-sitter Java fixtures.
- Run tests:
  ```sh
  cargo test -p ironoak-java
  ```
