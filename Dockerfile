FROM rust:1.100.1-alpine AS builder

RUN apk add --no-cache \
    build-base \
    openssl-dev \
    openssl-libs-static \
    pkgconfig

WORKDIR /app

COPY . .

ARG FEATURES=""
ENV SQLX_OFFLINE=true

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --no-default-features --features "$FEATURES" \
    && cp target/release/gambatee /gambatee

FROM alpine:latest

RUN apk add --no-cache \
    ca-certificates \
    font-noto \
    font-noto-emoji \
    && adduser -D -H gambatee

COPY --from=builder /gambatee /usr/local/bin/gambatee

USER gambatee

ENTRYPOINT ["/usr/local/bin/gambatee"]
