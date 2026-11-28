# `ironoak-python`

Declarative Python (Python 3.10–3.13) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 8 lexer modes for f-strings and triple-quoted strings) combined with Ironoak's native assembly **layout engine** (`.Llayout_next`) that generates logical `NEWLINE`, `INDENT`, and `DEDENT` tokens without rewriting source bytes or calling external C scanners. Incremental reparses preserve layout indentation stacks (`indent_stack[0..8]`) and bracket depth inside 640-byte `PrefixSnapshot` checkpoints.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 2 (`ModeGrammar`, 8 lexer modes) + native assembly layout (`INDENT`/`DEDENT`) |
| **Tables** | 294 symbols (120 terminals, 174 nonterminals) · 1,097 LR states · 619 productions · 1,364 DFA states |
| **Image Size** | `270.3 KB` compressed (`IRONOAK2`) / `2.6 MB` raw · **1.8 ms** cold boot |
| **Corpus Parity** | **1,385 / 1,385** clean (100%, matching Tree-sitter 1,385/1,385; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **115.3 MiB/s** full parse (**4.7x** vs Tree-sitter) · `235 µs` `edit_end` on 367 KB nested-dict file (**7.7x** speedup via snapshot resume) |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser, PythonIndexer};

// Full syntax tree
let mut parser = Parser::new(Language::python());
let tree = parser.parse("async def fetch(url: str) -> bytes:\n    return await get(url)\n")?;
assert!(!tree.root().has_error());

// Ultra-fast structural declaration index (no full AST)
let mut indexer = PythonIndexer::new();
let decls = indexer.index("class Service:\n    def run(self): pass\n")?;
assert_eq!(decls.len(), 2);
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language python grammars/python/corpus/valid.py --stats
ironoak --index-python grammars/python/corpus/valid.py --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-python-extension --release
ironoak --grammar ./target/release/libironoak_python_extension.dylib grammars/python/corpus/valid.py
```

## Supported Syntax
- Functions (`def`, `async def`), classes, decorators (`@...`), type annotations, PEP 695 generic type parameters (`def f[T](x: T):`, `type Alias[T] = ...`), positional-only `/` and keyword-only `*` parameters, `*args`, `**kwargs`, and `lambda`.
- Control flow: `if`/`elif`/`else`, `for`/`async for`/`else`, `while`/`else`, `with`/`async with` (including parenthesized multi-item contexts), `try`/`except`/`except*`/`else`/`finally`, `match`/`case` structural pattern matching, `return`, `yield`/`yield from`, `raise`, `assert`, `del`, `global`, `nonlocal`, `import`/`from ... import`.
- Expressions: walrus `:=`, conditional `a if c else b`, list/dict/set comprehensions & generator expressions (including multi-clause and trailing-comma forms), slicing, unpacking `*x` / `**d`, `await`, matrix multiply `@`, and f-strings / raw / bytes / triple-quoted strings.
- Physical line joining inside `(...)`, `[...]`, `{...}` and explicit `\` line continuations.

## Known Boundaries
- Indentation uses space counting up to 63 nonzero nesting levels; mixed tabs/spaces on an indented line report a layout diagnostic.
- Syntax-only parser: does not resolve scopes, imports, or semantic checks (e.g. `return` outside a function).
- `PythonIndexer` (the optional `--index-python` fast path) is a structural declaration scanner for `class` / `def` / `async def` and does not validate expressions.

## Corpus & Tests
- `corpus/valid.py`: representative Python corpus validated against Python's `ast.parse`.
- Pinned benchmarks cover `fastapi`, `django`, and `itsdangerous`.
- Run tests:
  ```sh
  cargo test -p ironoak --test coverage_python --test grammar_gaps_python --test layout --test layout_modes --test python_index
  ```
