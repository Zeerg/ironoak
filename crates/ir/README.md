# `ironoak-ir`

Zero-dependency **Unified Polyglot Semantic IR**, intra-procedural **CFG / Taint Engine**, and declarative **Query & Rule DSL** built on top of Ironoak's 23-language assembly CST engine.

`ironoak-ir` is the shared semantic layer designed for downstream repositories under [`ironoak-sec`](https://github.com/ironoak-sec) — including code-graph indexers (`ironoak-index`) and polyglot SAST scanners (`ironoak-sast`).

## Architecture

```
ironoak (assembly CST engine, 23 built-in language modes)
   │
   ▼
ironoak-ir (crates/ir — zero third-party deps)
   ├── model.rs     — FileIr, WorkspaceIr, Scope, Symbol, Import, CallSite, Binding, StringLiteral, Span
   ├── cfg.rs       — per-function BasicBlock CFG + worklist intra-procedural taint analyzer
   ├── extract/     — CST → IR lowerers for all 23 Ironoak languages (iterative/stack-safe)
   ├── dsl.rs       — declarative Query & Rule DSL (.ioq) lexer, parser, evaluator, table & JSON output
   └── main.rs      — `ironoak-ir` CLI (`stats`, `query`, `defs`, `callers`, `outline`)
```

## DSL Quick Reference

### Code-Graph Queries (`query`)
```
query public_unsafe_rust:
    match symbol
    where lang == "rust"
      and kind in [function, method]
      and visibility == public
      and has_modifier(unsafe)
      and not path ~= "*tests*"
    select qualified_name, signature
```

### Pattern Rules (`rule ... match`)
```
rule raw_pointer_ops:
    severity high
    message "Audit raw pointer slice or transmute call"
    match call
    where lang == "rust"
      and callee_name in ["transmute", "from_raw_parts", "from_raw_parts_mut", "set_len"]
      and not path ~= "*tests*"
      and not enclosing_has_attr("test")
```

### Intra-Procedural Taint Rules (`rule ... flow`)
```
rule command_injection:
    severity critical
    message "Untrusted parameter reaches command execution sink"
    flow
        from binding where kind == param
        through not call where callee_name in ["quote", "sanitize", "escape"]
        to call where callee_name in ["system", "popen", "eval", "exec", "Command"]
```

## CLI Examples
```sh
# Parallel polyglot workspace stats
cargo run --profile ci -p ironoak-ir --bin ironoak-ir -- stats .

# Cross-file symbol definitions and callers
cargo run --profile ci -p ironoak-ir --bin ironoak-ir -- defs Language .
cargo run --profile ci -p ironoak-ir --bin ironoak-ir -- callers ironoak_parse_with_resume .

# Run a DSL query (table or --json)
cargo run --profile ci -p ironoak-ir --bin ironoak-ir -- query \
  'match symbol where lang == "asm" and has_modifier(exported) select name' . --json

# Regenerate Ironoak's self-hosted DSM & hot-path architecture graphs
cargo run --profile ci -p ironoak-ir --example arch_graph
python3 tools/render_arch_graphs.py
```

## Tests

```sh
# Unit tests, self-hosted dogfooding, and 23-language IR / CFG / taint / .ioq matrix
cargo test -p ironoak-ir --profile ci
```
