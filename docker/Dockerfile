FROM rust:bookworm AS build

WORKDIR /workspace
ARG BROKER_DRE
ARG OFFICE_ADDRESS
ARG WEBSITE_DOMAIN
ARG PUBLIC_BASE_URL
ENV BROKER_DRE=${BROKER_DRE} \
    OFFICE_ADDRESS=${OFFICE_ADDRESS} \
    WEBSITE_DOMAIN=${WEBSITE_DOMAIN} \
    PUBLIC_BASE_URL=${PUBLIC_BASE_URL}
RUN rustup target add wasm32-unknown-unknown \
    && cargo install cargo-leptos --locked \
    && cargo install wasm-bindgen-cli --locked

COPY . .
RUN cargo leptos build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app \
    && mkdir -p /app/target/site /app/uploads \
    && chown -R app:app /app

WORKDIR /app
COPY --from=build --chown=app:app /workspace/target/release/backend /app/backend
COPY --from=build --chown=app:app /workspace/target/site /app/target/site
COPY --from=build --chown=app:app /workspace/target/release/hash.txt /app/hash.txt
USER app
ENV APP_HOST=0.0.0.0 APP_PORT=3000 UPLOAD_DIR=/app/uploads
EXPOSE 3000
CMD ["/app/backend"]
