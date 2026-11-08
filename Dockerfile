# Multi-stage build para Kombinat conforme padrões GOSPLAN e Lilya
FROM rust:1.82-alpine AS builder

RUN apk add --no-cache musl-dev openssl-dev git

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM alpine:3.20

RUN adduser -D -u 1000 -g 1000 appuser && \
    apk add --no-cache openssh-client docker-cli

WORKDIR /app
COPY --from=builder /app/target/release/kombinat /usr/local/bin/kombinat

USER 1000:1000

ENTRYPOINT ["/usr/local/bin/kombinat"]
