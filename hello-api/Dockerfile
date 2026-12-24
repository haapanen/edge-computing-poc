# syntax=docker/dockerfile:1
FROM rust:1.95-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/hello-api /hello-api

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /hello-api /hello-api
EXPOSE 8443
ENTRYPOINT ["/hello-api"]
