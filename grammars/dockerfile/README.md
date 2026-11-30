# `ironoak-dockerfile`

**Dockerfile and BuildKit** grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`) with dynamic `CAPTURE`/`BEGIN` heredocs, zero LR(1) conflicts, and full incremental token-cache reuse. Validated at **100% clean parse (212 / 212 valid Dockerfiles, 4/4 invalid negative tests rejected)** across `docker-library` (`postgres`, `python`, `golang`, `docker-rust`, `ruby`), `docker/awesome-compose`, and `moby/buildkit` — surpassing `tree-sitter-dockerfile` (29.96% on the same corpus).

## Usage

```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::dockerfile());
let tree = parser.parse("FROM rust:1.85 AS builder\nRUN cargo build --release\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

```sh
ironoak --language dockerfile Dockerfile --stats
ironoak --language dockerfile --query '(from_instruction) @f' Dockerfile

# Dynamic extension
cargo build -p ironoak-dockerfile-extension --release
ironoak --grammar ./target/release/libironoak_dockerfile_extension.dylib grammars/dockerfile/corpus/valid.Dockerfile
```

## Supported Syntax
- All 18 case-insensitive Dockerfile instructions (`FROM`, `RUN`, `CMD`, `ENTRYPOINT`, `COPY`, `ADD`, `ENV`, `ARG`, `LABEL`, `WORKDIR`, `EXPOSE`, `VOLUME`, `USER`, `SHELL`, `STOPSIGNAL`, `HEALTHCHECK`, `ONBUILD`, `MAINTAINER`).
- Parser directives (`# syntax=`, `# escape=`, `# check=`), backslash and Windows backtick line continuations with interleaved comments.
- BuildKit `--mount`, `--from`, `--chmod`, `--chown`, `--link`, `--platform` flags and `<<EOF` / `<<-EOF` / `<<'EOF'` / `<<"EOF"` heredocs in `RUN` and `COPY`.
- JSON exec arrays (`["/bin/sh", "-c"]`) cleanly disambiguated from POSIX shell test commands (`RUN [ "$X" = "1" ]`).
