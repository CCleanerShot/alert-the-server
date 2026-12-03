FROM rust:1.100-slim-bookworm AS build

WORKDIR /app

COPY ./Cargo.lock ./Cargo.toml /app/
COPY ./src /app/src
RUN cargo fetch
RUN cargo build --release
COPY . /app

FROM debian:bookworm-slim AS final

WORKDIR /app

# to support HTTPS
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates
COPY --from=build /app/.env /app/target/release/alert-laptop-turned-on /app/
ENTRYPOINT [ "/app/alert-laptop-turned-on" ]