# Dockerfile stub for AI Privacy Proxy
# This is a basic stub that will be expanded in future stories

FROM rust:1.75-slim as builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy Cargo files
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy the binary from builder
COPY --from=builder /app/target/release/ai-privacy-proxy /app/ai-privacy-proxy

# Copy configuration
COPY config ./config

# Create models directory
RUN mkdir -p /app/models

# Expose port
EXPOSE 8080

# Run the application
CMD ["/app/ai-privacy-proxy", "proxy"]
