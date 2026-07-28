FROM rust:1.97-bookworm AS builder

WORKDIR /workspace
COPY . .
RUN cargo install topcoat-cli --version 0.4.0 --locked \
    && topcoat asset bundle --package coldfront --release

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install --yes --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /workspace/target/release/coldfront /usr/local/bin/coldfront
COPY --from=builder /workspace/target/assets /usr/local/bin/assets

ENV HOST=0.0.0.0
ENV APP_ENV=staging
EXPOSE 3000

CMD ["coldfront"]
