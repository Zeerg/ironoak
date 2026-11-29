# `ironoak-asm`

Unified **GNU / Clang / LLVM Assembly** (`.s` / `.S`) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`, 2 lexer modes) with zero LR(1) conflicts to cover AArch64, x86_64 (both Intel and AT&T syntax), ARM, RISC-V, GAS directives and `.macro` bodies, and C preprocessor directives (`#define`, `#ifdef`, `#if`, `#include`, etc.) — including 100% of Ironoak's own `.S` runtime files.

## Usage

### Rust API
```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::asm());
let tree = parser.parse(".text\nmain:\n    mov x0, #0\n    ret\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

### CLI & Loadable Extension
```sh
ironoak --language asm crates/ironoak/asm/aarch64.S --stats
ironoak --language asm --query '(label) @l' crates/ironoak/asm/x86_64.S

# Dynamic extension (.dylib on macOS, .so on Linux, .dll on Windows)
cargo build -p ironoak-asm-extension --release
ironoak --grammar ./target/release/libironoak_asm_extension.dylib grammars/asm/corpus/valid.S
```

## Supported Syntax
- **Structure & Comments:** Line- and `;`-delimited statements, `\` line continuations, `/* ... */` and `//` comments, full-line and inline `# ...` comments, numeric (`1:`), local (`.Lfoo:`), global (`main:`), and C-macro (`ENTRY(name):`) labels, symbol assignments (`FOO = 16`, `. = . + 16`), and C preprocessor directives (`#define`, `#ifdef`, `#ifndef`, `#if`, `#elif`, `#else`, `#endif`, `#include`, `#pragma`, `#error`, linemarkers).
- **AArch64 & ARM:** `#imm` immediates, `=literal` ARM literal pools, dotted mnemonics (`b.hs`, `b.ne`), NEON vector lanes (`v0.16b`, `v0.b[0]`) and register lists (`{v16.16b, v17.16b}`, `{r0-r3, lr}`, `{v0.b}[0]`), pre-/post-indexed addressing (`[sp, #-192]!`, `[x13], #16`), shift/extend modifiers (`lsl #3`, `uxtw #2`, `lsl r3`), ELF/Mach-O relocations (`:lo12:sym`, `#:got_lo12:sym`, `sym@PAGE`, `sym@PAGEOFF`), and directional local label references (`1f`, `1b`).
- **x86_64 (Intel & AT&T):** `.intel_syntax noprefix`, sized memory operands (`byte ptr`, `word ptr`, `dword ptr`, `qword ptr`, `xmmword ptr`, ...), complex SIB addressing (`[rbp + rax*8 - 16]`, `16(%rbp,%rcx,4)`, `(,%rax,8)`), segment overrides (`fs:[0x28]`, `%fs:0x28(%rip)`), AT&T `%reg`, `$imm`, `%st(0)`, indirect calls/jumps (`*%rax`, `*(%rdi)`), `@PLT`/`@GOTPCREL`, `lock`/`rep`/`repe`/`repne` prefixes, and AVX-512 decorators (`{k1}{z}`, `{1to16}`).
- **RISC-V:** Dotted FP/compressed mnemonics (`fadd.d`, `fmv.w.x`, `c.addi`), `offset(base)` memory operands (`24(sp)`), and `%hi(sym)` / `%lo(sym)(a0)` / `%pcrel_hi(sym)` / `%pcrel_lo(1b)` relocations.
- **GAS Directives & Macros:** `.section`, `.globl`, `.type`, `.size`, `.p2align 4,,15`, `.equ`/`.set`, `.cfi_*`, `.file`/`.loc`, `.if`/`.else`/`.endif`, `.macro`/`.endm` with `\param`, `\@`, and `\()` token pasting.

## Corpus & Tests
- `corpus/valid.S`: representative multi-architecture GAS / CPP corpus.
- Run tests (including full dogfooding of all 4 Ironoak `.S` runtime files):
  ```sh
  cargo test -p ironoak-asm
  cargo test -p ironoak --test coverage_asm
  ```
