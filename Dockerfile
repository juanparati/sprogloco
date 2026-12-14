# syntax=docker/dockerfile:1

# Alpine's C library is musl, not glibc, so the binary is compiled on Alpine too: a glibc
# build produces a loader error at startup there instead of a server. Every stage stays on
# the same Alpine release.
ARG RUST_IMAGE=rust:1-alpine3.25
ARG NODE_IMAGE=node:24-alpine3.25
ARG RUNTIME_IMAGE=alpine:3.25

FROM ${RUST_IMAGE} AS chef
WORKDIR /build
# The bundled SQLite, mimalloc and ring compile C against the musl headers.
RUN apk add --no-cache musl-dev
RUN cargo install cargo-chef --locked

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS rust-builder
COPY --from=planner /build/recipe.json recipe.json
# Dependencies compile into their own layer, so a change to src/ doesn't rebuild
# laravel-rust, aisdk and the bundled SQLite from scratch.
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --locked --bin sprogloco

FROM ${NODE_IMAGE} AS asset-builder
WORKDIR /build
COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
RUN npm run build

FROM ${RUNTIME_IMAGE} AS runtime

# ca-certificates: the AI providers are called over TLS and the trust store is the
# system's. curl: the health check below. sqlite: backups, and the entrypoint's check
# for whether an administrator exists yet. setpriv drops to the app user.
RUN apk add --no-cache ca-certificates curl sqlite setpriv \
    && command -v setpriv > /dev/null

RUN addgroup -g 1000 app \
    && adduser -u 1000 -G app -D -s /sbin/nologin app

WORKDIR /app

COPY --from=rust-builder /build/target/release/sprogloco /usr/local/bin/sprogloco
COPY public ./public
COPY --from=asset-builder /build/public/build ./public/build
COPY resources/views ./resources/views
COPY .env.docker ./.env
COPY --chmod=0755 docker/entrypoint.sh /usr/local/bin/entrypoint

EXPOSE 8000

# A 200 means the process is up and accepting connections. It does not mean the
# application works: /up answers before the encryption key or the database are usable.
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/up || exit 1

ENTRYPOINT ["/usr/local/bin/entrypoint"]
CMD ["sprogloco"]
