# Starter

A complete small website in Rust: one finished page, and one interactive part that runs in the browser. Copy this folder to start a new site. [Building websites in Rust](../RUST-GUIDE.md) explains how it works and what to add next.

You need [Rust](https://rustup.rs). `rustup` installs the version in `rust-toolchain.toml` by itself.

```bash
cargo run -p generate -- preview
```

This writes the site to `dist/` and serves it at `http://127.0.0.1:4180`. Without `-- preview`, it only writes the files.

| Command | What it does |
|---|---|
| `cargo test` | Runs the tests. |
| `cargo clippy --all-targets -- -D warnings` | Checks for common mistakes. |
| `cargo fmt` | Formats the code. |
