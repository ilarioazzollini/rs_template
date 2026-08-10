cd /root/my_project_name
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --all-targets
cargo test --workspace --all-targets
# `--all-targets` skips doctests, so run them separately.
cargo test --workspace --doc
