# syntax=docker/dockerfile:1
# Build: docker build -f deploy/Dockerfile -t karb .
# The image holds three static binaries, /karb (a site), /karb-hub (the
# Bale hub, #137) and /karb-agent (the host agent, #191), built together
# with the same features and version; config and data are mounted at run
# time. `--output type=local` exports all three.

# The dashboard build is CPU-independent, so it always runs natively (no emulation).
FROM --platform=$BUILDPLATFORM node:26-slim AS dashboard
WORKDIR /src/web/dashboard
# Node 26 dropped corepack; bootstrap a pinned pnpm (npm is used only for this).
RUN npm install -g pnpm@9.15.4
COPY web/dashboard/package.json web/dashboard/pnpm-lock.yaml ./
# The pnpm store survives in a BuildKit cache, so a lockfile change only
# downloads what changed; node_modules itself stays in the layer.
RUN --mount=type=cache,id=karb-pnpm-store,target=/pnpm-store \
    pnpm install --frozen-lockfile --store-dir /pnpm-store --package-import-method copy
COPY web/dashboard/ ./
# The commit names the build (svelte.config.js); .git is not in the context.
ARG KARB_BUILD=
RUN KARB_BUILD="$KARB_BUILD" pnpm build

# The compiler runs natively on the build host and cross-compiles to the
# target: on an Apple-silicon Mac this avoids emulating amd64, which dominated
# the build time. zig is only the C cross-compiler (ring, bundled SQLite; it
# ships musl headers for every target); rustc links with rust-lld against its
# own self-contained musl, as the native musl-gcc build did (static-pie).
FROM --platform=$BUILDPLATFORM rust:1.99-bookworm AS server
ARG TARGETARCH
# Pinned; bump the version together with its sha256 below.
ARG ZIG_VERSION=0.17.0
RUN apt-get update \
 && apt-get install -y --no-install-recommends rsync xz-utils \
 && apt-get clean
# The archive (53 MB) is kept in a BuildKit cache, so a lost layer does not
# mean a new download, and a slow or broken line goes on where it stopped;
# its sum is checked every time (deploy/fetch-kept.sh). ZIG_WAIT: the seconds one
# build waits for the download before it ends red; the part fetched is kept.
# 90 minutes: at 20 KB/s the file took 45 (v0.18.53), and a release has made
# its tag before this build, so giving up early is worse than waiting. A line
# that stands still is tried again after 30 s whatever this number is.
COPY deploy/fetch-kept.sh /usr/local/bin/fetch-kept
ARG ZIG_WAIT=5400
RUN --mount=type=cache,id=karb-zig,target=/kept,sharing=locked set -eu; \
    case "$(uname -m)" in \
      aarch64) sha=9e8d11661d4ae3bd57702a3832781e23ad151dde5798e16a5ccd503f65234ff8 ;; \
      x86_64) sha=1cbe9df9f27e6b78d14ccbca43b6703a404ef79ef1c463de901d7f088d4e2026 ;; \
      *) echo "unsupported build host $(uname -m)" >&2; exit 1 ;; \
    esac; \
    zig=$(fetch-kept "https://ziglang.org/download/$ZIG_VERSION/zig-$(uname -m)-linux-$ZIG_VERSION.tar.xz" "$sha" /kept "$ZIG_WAIT"); \
    mkdir /opt/zig && tar -xJf "$zig" -C /opt/zig --strip-components=1; \
    ln -s /opt/zig/zig /usr/local/bin/zig; zig version
WORKDIR /src
COPY rust-toolchain.toml ./
RUN case "$TARGETARCH" in \
      amd64) echo x86_64-unknown-linux-musl ;; \
      arm64) echo aarch64-unknown-linux-musl ;; \
      *) echo "unsupported arch $TARGETARCH" >&2; exit 1 ;; \
    esac > /target && rustup target add "$(cat /target)"
# The C compiler and archiver for the target. cc-rs adds its own --target
# (a Rust triple zig does not parse); the wrapper drops it for zig's own.
COPY --chmod=755 <<'EOF' /usr/local/bin/target-cc
#!/bin/sh
for a; do shift; case "$a" in --target=*) ;; *) set -- "$@" "$a" ;; esac; done
exec zig cc -target "$(sed 's/-unknown//' /target)" -fno-sanitize=all "$@"
EOF
COPY --chmod=755 <<'EOF' /usr/local/bin/target-ar
#!/bin/sh
exec zig ar "$@"
EOF
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY themes ./themes
COPY packs ./packs
# The country files, made into constants at compile time (crates/countries).
COPY countries ./countries
COPY design ./design
# The What's new page embeds the release notes at compile time (#456); without this the build fails (v0.18.9).
COPY docs/releases ./docs/releases
# Read into the program at compile time (crates/server/src/fleet/domain.rs).
COPY deploy/cdn-ranges.txt ./deploy/cdn-ranges.txt
# The built-in brand (crates/server/src/brand.rs).
COPY brand ./brand
COPY --from=dashboard /src/web/dashboard/build ./web/dashboard/build
ARG FEATURES=leads
# The release tag (`karb --version`, `karb-hub --version`, H0-14); .git
# is not in the build context. Only the three binary crates read it (build.rs),
# so a new tag recompiles those three, not the dependency graph.
ARG KARB_VERSION=
# The commit the binary is built from (`/v1/version`, the dashboard's "build"); the
# release scripts pass `git rev-parse --short=12 HEAD`. Empty = "unknown".
ARG KARB_BUILD=
# Incremental release build: the cargo registry and the build folder live in
# BuildKit caches that outlast this layer. Sources are mirrored into the cache
# with --checksum, so only files whose content changed get a new mtime; cargo's
# mtime check then rebuilds exactly what changed, even when the build context
# comes from a different checkout. The binaries are copied out of the cache,
# which is not part of the image.
RUN --mount=type=cache,id=karb-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=karb-cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=karb-release-build,target=/work,sharing=locked \
    set -eu; t=$(cat /target); v=$(echo "$t" | tr a-z- A-Z_); \
    mkdir -p /work/src; \
    rsync -rl --checksum --delete /src/ /work/src/; \
    cd /work/src; \
    env "CC_$t=target-cc" "AR_$t=target-ar" "CARGO_TARGET_${v}_LINKER=rust-lld" \
      KARB_VERSION="$KARB_VERSION" KARB_BUILD="$KARB_BUILD" CARGO_TARGET_DIR=/work/target cargo build --release --locked \
      --bin karb --bin karb-hub --bin karb-agent --target "$t" \
      --no-default-features --features "$FEATURES"; \
    cp "/work/target/$t/release/karb" /karb; \
    cp "/work/target/$t/release/karb-hub" /karb-hub; \
    cp "/work/target/$t/release/karb-agent" /karb-agent

FROM scratch
COPY --from=server /karb /karb
COPY --from=server /karb-hub /karb-hub
COPY --from=server /karb-agent /karb-agent
USER 65532:65532
VOLUME ["/data"]
EXPOSE 8080
ENTRYPOINT ["/karb"]
CMD ["serve", "--config", "/etc/karb/site.toml"]
