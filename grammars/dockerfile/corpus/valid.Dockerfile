# syntax=docker/dockerfile:1.7
# check=error=true
ARG RUST_VERSION=1.85
FROM --platform=$BUILDPLATFORM rust:${RUST_VERSION}-bookworm AS builder

WORKDIR /src
ENV CARGO_TERM_COLOR=always \
    RUSTFLAGS="-D warnings"

COPY --link Cargo.toml Cargo.lock ./
COPY --link crates ./crates

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    # Build the release binary
    cargo build --release -p ironoak && \
    cp target/release/ironoak /out/ironoak

RUN --mount=type=bind,target=. <<'EOF'
set -euo pipefail
echo "Verifying build artifacts"
ls -la /out/ironoak
EOF

COPY --chmod=755 <<-EOT /usr/local/bin/entrypoint.sh
	#!/bin/sh
	exec /usr/local/bin/ironoak "$@"
EOT

FROM debian:bookworm-slim AS runtime
LABEL org.opencontainers.image.title="Ironoak" \
      org.opencontainers.image.license="MIT OR Apache-2.0"
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /out/ironoak /usr/local/bin/ironoak
COPY --from=builder /usr/local/bin/entrypoint.sh /usr/local/bin/entrypoint.sh
EXPOSE 8080/tcp
VOLUME ["/data"]
USER 1000:1000
SHELL ["/bin/sh", "-c"]
STOPSIGNAL SIGTERM
HEALTHCHECK --interval=30s --timeout=3s --retries=3 CMD ["ironoak", "--help"]
ONBUILD RUN echo "derived image"
ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
CMD ["--stats"]
