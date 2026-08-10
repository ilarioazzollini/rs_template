# rs_template

Template repository for Rust projects. After you create a new repository using
this one as template, search and replace all "my_project_name" with the desired
name.

The repository is organized as a
[cargo workspace](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)
under `rs-ws/`. The Rust toolchain is pinned in `rust-toolchain.toml` (replace
`"stable"` with an exact version such as `"1.90.0"` to fully pin it).

## Build the Docker container image

```bash
docker build -f docker/Dockerfile -t my_project_name-rs-dev:latest .
```

## Run a Docker container

```bash
docker run -it --rm --network=host --privileged -v .:/root/my_project_name -w /root/my_project_name my_project_name-rs-dev:latest bash
```

## Format, lint, build and test (inside the container)

```bash
bash -e /root/my_project_name/scripts/fmt_clippy_build_test.sh
```

## Run the application

```bash
cargo run --bin my_project_name_app
```

## Coverage

Run the tests under coverage and produce an HTML report. Fails if line coverage
falls below 80% (the threshold enforced in CI).

```bash
bash -e /root/my_project_name/scripts/coverage.sh
```

## API documentation

```bash
cargo doc --workspace --no-deps --open
```

## The mdbook

```bash
bash -e /root/my_project_name/scripts/build_docs.sh
```

## Using VSCode

Needed extensions on the host PC:

```bash
code --force --install-extension ms-azuretools.vscode-containers
code --force --install-extension ms-vscode-remote.remote-containers
```
