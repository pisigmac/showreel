# Multi-stage build for Showreel
FROM rust:1.78-slim-bookworm AS builder

RUN apt-get update && apt-get install -y     pkg-config     libssl-dev     libfontconfig1-dev     && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY dashboard ./dashboard
COPY migrations ./migrations
COPY config ./config

# Build Rust binary
RUN cargo build --release

# Build dashboard
RUN apt-get update && apt-get install -y nodejs npm
WORKDIR /app/dashboard
RUN npm install && npm run build

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y     ffmpeg     chromium     fonts-dejavu-core     libfontconfig1     ca-certificates     && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/showreel /usr/local/bin/showreel
COPY --from=builder /app/dashboard/dist /app/dashboard/dist
COPY --from=builder /app/migrations /app/migrations
COPY --from=builder /app/config /app/config

ENV SHOWREEL_DASHBOARD_STATIC=/app/dashboard/dist
ENV CHROME_BIN=/usr/bin/chromium

EXPOSE 8080

ENTRYPOINT ["showreel"]
CMD ["dashboard", "--port", "8080"]
