# `ironoak-php`

Declarative PHP (PHP 7–8.4) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 10 lexer modes) to handle mixed HTML/PHP documents (`<?php ... ?>`, `<?= ... ?>`, `<? ... ?>`), interpolated double-quoted strings, and PHP 7.3+ flexible heredocs & nowdocs (`<<<EOT`, `<<<'EOT'`) with closing-indentation validation directly in assembly. Also exports a PHP-only mode grammar (`Language::php_only()`) for source without HTML open tags.

## Profile & Verified Benchmarks

| Metric | Value |
| :--- | :--- |
| **ABI** | ABI 2 (`ModeGrammar`, 10 modes mixed / 9 modes `php_only`) |
| **Tables** | 406 symbols (193 terminals, 213 nonterminals) · 2,080 LR states · 1,020 productions · 1,738 DFA states |
| **Image Size** | `628.0 KB` compressed (`IRONOAK2`) / `5.1 MB` raw |
| **Corpus Parity** | **12,594 / 12,596** UTF-8 files clean (99.98% vs Tree-sitter 12,587/12,596; 0 parity gaps on pinned + upstream corpora) |
| **Throughput** | **107.1 MiB/s** full parse (**4.9x** vs Tree-sitter across 95.5 MB Laravel/Symfony corpus) · `654 µs` `edit_end` on 462 KB file |

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::php());
let tree = parser.parse("<?php\nfunction greet(string $name): string { return \"Hi $name\"; }\n")?;
assert!(!tree.root().has_error());

// PHP-only mode (no <?php opening tag required)
let mut php_only = Parser::new(Language::php_only());
let body = php_only.parse("$x = match ($v) { 1 => 'one', default => 'other' };")?;
assert!(!body.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language php grammars/php/corpus/valid.php --stats

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-php-extension --release
ironoak --grammar ./target/release/libironoak_php_extension.dylib grammars/php/corpus/valid.php
```

## Supported Syntax
- Mixed inline HTML text and PHP tags (`<?php`, `<?=`, `?>`), including tag switches inside control-flow blocks and alternative colon syntax (`if (...): ... endif;`, `foreach (...): ... endforeach;`, `switch (...): ... endswitch;`).
- `namespace` (statement and braced), `use` (group, function, const, aliased), `class`, `interface`, `trait`, `enum` (backed & unit), anonymous classes, PHP 8 attributes `#[...]`, constructor property promotion, `readonly` classes/properties, typed constants, union/intersection/DNF/nullable types.
- Closures (`function (...) use (...)`), arrow functions (`fn(...) => ...`), `match` expressions, nullsafe `?.` / `?->`, null-coalescing `??` / `??=`, named arguments, first-class callable syntax `foo(...)`, spread `...`, `yield` / `yield from`, `try`/`catch`/`finally`.
- Single-quoted, double-quoted (with `$var`, `{$expr}`, `${var}` interpolation), backtick shell strings, and heredocs/nowdocs with PHP 7.3+ uniform closing-indentation verification.

## Known Boundaries
- Inline HTML sections outside `<?php ... ?>` tags are preserved as inline text tokens rather than nested HTML ASTs.
- Syntax-only parser: does not resolve namespaces, autoloaders, or runtime dynamic variable names.
- Requires valid UTF-8 input (non-UTF-8 byte fixtures are rejected at the host boundary).

## Corpus & Tests
- `corpus/valid.php`: representative PHP 8 syntax fixtures verified with `php -n -l`.
- Pinned benchmarks cover `laravel` and `symfony` (~95.5 MB, 12,596 UTF-8 files).
- Run tests:
  ```sh
  cargo test -p ironoak --test web_languages --test parity_php
  ```
