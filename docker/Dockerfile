FROM ubuntu:26.04

ENV HOME=/root

WORKDIR ${HOME}

ENV DEBIAN_FRONTEND="noninteractive"

ENV TZ="Europe/Rome"
RUN apt-get update && apt-get install -y \
    tzdata \
    locales \
    && rm -rf /var/lib/apt/lists/*
RUN locale-gen en_US en_US.UTF-8 \
    && update-locale LC_ALL=en_US.UTF-8 LANG=en_US.UTF-8
ENV LANG=en_US.UTF-8

# System dependencies required by rustup and common crates.
RUN apt-get update && apt-get install -q -y \
    build-essential \
    curl \
    ca-certificates \
    pkg-config \
    libssl-dev \
    git \
    python3 \
    && rm -rf /var/lib/apt/lists/*

# Configure rustup.
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

# Install Rust via rustup. The actual toolchain version used by the project is
# pinned in rust-toolchain.toml; `stable` here bootstraps the image and is used
# unless the project pins a different channel.
RUN curl https://sh.rustup.rs -sSf | sh -s -- \
    -y \
    --no-modify-path \
    --default-toolchain stable

# Components needed for formatting, linting, IDE support and coverage.
RUN rustup component add \
    rustfmt \
    clippy \
    rust-analyzer \
    llvm-tools

# Extra tooling: the mdbook documentation generator and coverage.
RUN cargo install \
    mdbook \
    cargo-llvm-cov
