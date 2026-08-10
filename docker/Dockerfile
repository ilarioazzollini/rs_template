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

# Install rustup without a default toolchain. The exact toolchain (channel and
# components) is defined by rust-toolchain.toml and installed at build time in
# the next step, so the image is self-contained and the file stays the single
# source of truth (a non-Docker user with rustup gets the same toolchain from
# the same file).
RUN curl https://sh.rustup.rs -sSf | sh -s -- \
    -y \
    --no-modify-path \
    --default-toolchain none

# Install the toolchain and its components pinned by rust-toolchain.toml at build
# time, rather than on the first `cargo` invocation at runtime. `rustup show`
# reads the file and installs the channel plus every listed component.
COPY rust-toolchain.toml ${HOME}/rust-toolchain.toml
RUN rustup show

# Extra tooling: the mdbook documentation generator and coverage.
RUN cargo install \
    mdbook \
    cargo-llvm-cov
