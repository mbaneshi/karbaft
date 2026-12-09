# syntax=docker/dockerfile:1
# Build: docker build -f deploy/Dockerfile -t ground .
# The image holds two static binaries, /ground (a site) and /ground-hub (the
# Bale hub, #137), built together with the same features and version; config
# and data are mounted at run time. `--output type=local` exports both.

# The dashboard build is CPU-independent, so it always runs natively (no emulation).
FROM --platform=$BUILDPLATFORM node:26-slim AS dashboard
WORKDIR /src/web/dashboard
# Node 26 dropped corepack; bootstrap a pinned pnpm (npm is used only for this).
RUN npm install -g pnpm@9.15.4
COPY web/dashboard/package.json web/dashboard/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY web/dashboard/ ./
RUN pnpm build

FROM rust:1.99-bookworm AS server
ARG TARGETARCH
RUN apt-get update \
 && apt-get install -y --no-install-recommends musl-tools \
 && apt-get clean
WORKDIR /src
COPY rust-toolchain.toml ./
RUN case "$TARGETARCH" in \
      amd64) echo x86_64-unknown-linux-musl ;; \
      arm64) echo aarch64-unknown-linux-musl ;; \
      *) echo "unsupported arch $TARGETARCH" >&2; exit 1 ;; \
    esac > /target && rustup target add "$(cat /target)"
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY themes ./themes
COPY packs ./packs
COPY --from=dashboard /src/web/dashboard/build ./web/dashboard/build
ARG FEATURES=leads
# The release tag (`ground --version`, `ground-hub --version`, H0-14); .git
# is not in the build context.
ARG GROUND_VERSION=
RUN GROUND_VERSION="$GROUND_VERSION" CC=musl-gcc cargo build --release --locked \
      --bin ground --bin ground-hub --target "$(cat /target)" \
      --no-default-features --features "$FEATURES" \
 && cp "target/$(cat /target)/release/ground" /ground \
 && cp "target/$(cat /target)/release/ground-hub" /ground-hub

FROM scratch
COPY --from=server /ground /ground
COPY --from=server /ground-hub /ground-hub
USER 65532:65532
VOLUME ["/data"]
EXPOSE 8080
ENTRYPOINT ["/ground"]
CMD ["serve", "--config", "/etc/ground/site.toml"]
