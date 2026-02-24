# Stage 1: Build the frontend
FROM oven/bun:1 AS frontend-builder
WORKDIR /app/frontend
COPY frontend/package.json frontend/bun.lock* ./
RUN bun install --frozen-lockfile
COPY frontend/ .
RUN bun run build

# Stage 2: Build the Rust binaries
FROM rust:1.88-bookworm AS rust-builder
WORKDIR /app

# Install system dependencies for image processing
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    nasm \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace manifests first for better caching
COPY Cargo.toml Cargo.lock ./
COPY crates/qr-core/Cargo.toml crates/qr-core/Cargo.toml
COPY crates/qr-api/Cargo.toml crates/qr-api/Cargo.toml
COPY crates/qr-cli/Cargo.toml crates/qr-cli/Cargo.toml

# Create dummy src files for dependency caching
RUN mkdir -p crates/qr-core/src crates/qr-api/src crates/qr-cli/src \
    && echo "pub fn dummy() {}" > crates/qr-core/src/lib.rs \
    && echo "fn main() {}" > crates/qr-api/src/main.rs \
    && echo "fn main() {}" > crates/qr-cli/src/main.rs

# Build dependencies only (cached layer)
RUN cargo build --release 2>/dev/null || true

# Copy actual source code
COPY crates/ crates/

# Touch the source files to invalidate the cache
RUN touch crates/qr-core/src/lib.rs crates/qr-api/src/main.rs crates/qr-cli/src/main.rs

# Build the actual binaries
RUN cargo build --release

# Stage 3: Runtime image
FROM debian:bookworm-slim AS runtime
WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy binaries
COPY --from=rust-builder /app/target/release/qr-api /app/qr-api
COPY --from=rust-builder /app/target/release/qr-cli /app/qr-cli

# Copy frontend static files
COPY --from=frontend-builder /app/frontend/dist /app/frontend/dist

# Set environment
ENV HOST=0.0.0.0
ENV PORT=3000
ENV FRONTEND_DIR=/app/frontend/dist
ENV RUST_LOG=info

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3000/health || exit 1

# Run the API server
CMD ["/app/qr-api"]
