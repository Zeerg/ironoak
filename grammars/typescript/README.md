# `ironoak-typescript`

Declarative **TypeScript** and **JavaScript** (ES2024 / TS 5.x) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Exports both `Language::typescript()` and `Language::javascript()` from a shared grammar builder using **ABI 5** (`PrefixGrammar`), combining 15 lexer modes (for regex vs division disambiguation and nested `${...}` template literals), in-place ambiguity rollback (ABI 4, e.g. arrow functions vs parenthesized expressions and generics vs `<`), and parser-selected prefix splitting (ABI 5, e.g. splitting `>>` / `>=` inside nested generic type arguments).

## Profile & Verified Benchmarks

| Metric | TypeScript | JavaScript |
| :--- | :--- | :--- |
| **ABI** | ABI 5 (`PrefixGrammar`, 15 lexer modes) | ABI 5 (`PrefixGrammar`, 15 lexer modes) |
| **Tables** | 578 symbols · 5,971 LR states · 2,372 productions · 8,991 DFA states | 578 symbols · 5,677 LR states · 2,307 productions · 8,541 DFA states |
| **Image Size** | `2.1 MB` (`IRONOAK2`) / `31.1 MB` raw · **18.6 ms** cold boot | `2.0 MB` (`IRONOAK2`) / `29.6 MB` raw · **21.3 ms** cold boot |
| **Corpus Parity** | **2,517 / 2,519** clean (99.9% vs TS 2,479/2,519; 0 gaps) | **142 / 142** clean (100%, matching TS 142/142; 0 gaps) |
| **Throughput** | **92.0 MiB/s** (**4.6x** vs Tree-sitter) · `154 µs` `edit_end` | **81.2 MiB/s** (**4.2x** vs Tree-sitter) · `45 µs` `edit_end` |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut ts = Parser::new(Language::typescript());
let ts_tree = ts.parse("export type Result<T, E = Error> = { ok: true; value: T } | { ok: false; error: E };")?;
assert!(!ts_tree.root().has_error());

let mut js = Parser::new(Language::javascript());
let js_tree = js.parse("export const sum = (...xs) => xs.reduce((a, b) => a + b, 0);")?;
assert!(!js_tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language typescript grammars/typescript/corpus/valid.ts --stats
ironoak --language javascript path/to/index.js --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-typescript-extension --release
ironoak --grammar ./target/release/libironoak_typescript_extension.dylib grammars/typescript/corpus/valid.ts
```

## Supported Syntax
- **ES2024 JavaScript:** `import`/`export` (named, default, namespace, `import()` dynamic, `import.meta`), `var`/`let`/`const`, destructuring (array/object/rest/default), functions, generators (`function*`), `async`/`await`, `for await ... of`, arrow functions (sync & async, shorthand & destructured params), classes (`extends`, `#private` fields/methods, `static` blocks, getters/setters, computed keys, decorators `@...`), template literals & tagged templates, regex literals, optional chaining `?.`, nullish coalescing `??`/`??=`, logical assignment `&&=`/`||=`, exponentiation `**`, `BigInt`, binary/octal/hex/numeric-separator literals, `switch`, `try`/`catch`/`finally`, `delete`/`typeof`/`void`/`in`/`instanceof`.
- **TypeScript 5.x:** `type` aliases, `interface`, `enum` / `const enum`, `namespace` / `declare` ambient declarations, `import type` / `export type`, generics (defaults, constraints, `const` type params, variance `in`/`out`, nested `>>` closing brackets), union/intersection/tuple (labeled & variadic)/mapped/conditional (`infer`)/indexed-access/template-literal/`keyof`/`typeof` types, `as` / `satisfies` / non-null `!` assertions, `readonly` / `public` / `private` / `protected` / `override` / `abstract` / definite assignment `!:` class members, call/construct/index signatures, overload signatures, type predicates (`x is T`, `asserts x is T`), and JSX/TSX elements.

## Known Boundaries
- Syntax-only parser: does not perform TypeScript type checking, module resolution, or strict-mode semantic diagnostics.
- Automatic Semicolon Insertion (ASI) is modeled structurally across statements and declarations; deliberately ambiguous newline-separated expression statements may require explicit semicolons.
- Identifiers focus on ASCII + standard JS identifier patterns; block comments are not nested.

## Corpus & Tests
- `corpus/valid.ts`, `corpus/stress.ts`, and 60+ targeted feature & negative corpora in `grammars/typescript/corpus/` (verified against native TypeScript 5.9).
- Pinned benchmarks cover `hono`, `nestjs`, and `express`, plus upstream Tree-sitter TypeScript & JavaScript suites.
- Run tests:
  ```sh
  cargo test -p ironoak-typescript
  cargo test -p ironoak --test web_languages --test parity_typescript
  ```
