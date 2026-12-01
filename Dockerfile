

FROM rust:1-bookworm AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y \
    pkg-config \
    libxkbcommon-dev \
    libwayland-dev \
    libx11-dev \
    libvulkan-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked --bin main



FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && apt-get install -y \
    libxkbcommon0 \
    libwayland-client0 \
    libwayland-cursor0 \
    libwayland-egl1 \
    libx11-6 \
    libvulkan1 \
    mesa-vulkan-drivers \
    libegl1 \
    libgl1 \
    libfontconfig1 \
    libfreetype6 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder \
    /app/target/release/system-terminal \
    /usr/local/bin/main

CMD ["/usr/local/bin/system-terminal"]
