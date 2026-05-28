FROM rust:1.95.0-bookworm AS chef

WORKDIR /usr/local/src/palisade

RUN cargo install cargo-chef --version 0.1.77 --locked

# --- Plan: extract a recipe of the workspace dependency graph ----------
# Only Cargo.toml / Cargo.lock changes invalidate this layer.
FROM chef AS planner

COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# --- Cook: build every dependency from the recipe ----------------------
# This layer is cached as long as recipe.json (i.e. the dep graph) is
# stable. Source changes do not invalidate it.
FROM chef AS builder

COPY --from=planner /usr/local/src/palisade/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

# --- Build the actual workspace binaries -------------------------------
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim AS runtime

RUN \
    apt-get update && \
    apt-get install -y --no-install-recommends \
    ca-certificates=20230311+deb12u1 \
    libssl3=3.0.17-1~deb12u2 && \
    rm -rf /var/lib/apt/lists/* && \
    addgroup \
    --system \
    --gid 1000 \
    palisade && \
    adduser \
    --system \
    --no-create-home \
    --disabled-login \
    --uid 1000 \
    --gid 1000 \
    palisade

USER palisade

FROM runtime AS forage

COPY --from=builder /usr/local/src/palisade/target/release/forage /usr/local/bin/forage

EXPOSE 80

ENTRYPOINT [ "forage" ]

FROM runtime AS assay

COPY --from=builder /usr/local/src/palisade/target/release/assay /usr/local/bin/assay

EXPOSE 80

ENTRYPOINT [ "assay" ]

# --- HTTP server images (FaaS targets) ---------------------------------
FROM runtime AS forage-server

COPY --from=builder /usr/local/src/palisade/target/release/forage-server /usr/local/bin/forage-server

EXPOSE 8888

ENTRYPOINT [ "forage-server" ]

FROM runtime AS assay-server

COPY --from=builder /usr/local/src/palisade/target/release/assay-server /usr/local/bin/assay-server

EXPOSE 8888

ENTRYPOINT [ "assay-server" ]
