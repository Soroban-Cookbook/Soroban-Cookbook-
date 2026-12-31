# Installation

This guide sets up Rust, the WebAssembly build target, Stellar CLI, and the Soroban Cookbook workspace so you can test and build a contract. For a shorter explanation of the stack, see [Prerequisites](./prerequisites.md).

## 1. Install Rust with rustup

Install Rust from [rustup.rs](https://rustup.rs/). Use `rustup` rather than a distribution package so the repository can select its pinned compiler:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
. "$HOME/.cargo/env"
```

The repository's `rust-toolchain.toml` selects Rust **1.96.0**, requests the `rust-src` component, and installs **`wasm32v1-none`**. Do not substitute `wasm32-unknown-unknown`. Verify from the repository root and ensure the target is installed:

```bash
rustup show
rustup target add wasm32v1-none
rustup target list --installed
```

You should see the active 1.96.0 toolchain and `wasm32v1-none` in the installed list. `.cargo/config.toml` adds Soroban-compatible rustflags for that target, so always pass `--target wasm32v1-none`; `rustup show active-toolchain` should also report 1.96.0. See the [official Stellar setup guide](https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup) for platform prerequisites such as a C linker.

## 2. Install Stellar CLI

Install the CLI from crates.io, then confirm it is on your `PATH`:

```bash
cargo install --locked stellar-cli
stellar --version
```

The official [CLI installation guide](https://developers.stellar.org/docs/tools/cli/install-cli) also documents prebuilt installers and updates. `cargo install` compiles the CLI locally, so the first run can take several minutes. A successful `stellar --version` prints the installed CLI version and confirms Cargo's binary directory is on your `PATH`.

## 3. Clone and run the tests

Clone the repository, enter the checkout, and run the Hello World package:

```bash
git clone https://github.com/Soroban-Cookbook/Soroban-Cookbook-.git
cd Soroban-Cookbook-
cargo test -p hello-world
```

The first test run downloads dependencies and compiles the pinned toolchain. A successful run reports `test result: ok` for the `hello-world` package. To produce the deployable contract:

```bash
cargo build -p hello-world --target wasm32v1-none --release
ls target/wasm32v1-none/release/hello_world.wasm
```

The workspace keeps the target triple explicit, so every example produces its `.wasm` file under `target/wasm32v1-none/release/`. If you see output instead under `target/release/`, add the `--target wasm32v1-none` flag.

## Troubleshooting common failures

- **`wasm32v1-none` not found:** run `rustup target add wasm32v1-none` inside this checkout, then repeat the build with `--target wasm32v1-none`. Do not substitute `wasm32-unknown-unknown`.
- **An old `rustc` is used or toolchain download stalls:** run `rustup show` from the repository root so `rust-toolchain.toml` selects Rust 1.96.0; confirm `rustup which cargo` points into `~/.cargo/bin`.
- **`stellar: command not found`:** run `. "$HOME/.cargo/env"` or add `$HOME/.cargo/bin` to `PATH`, then open a new shell and retry `stellar --version`.

**Next steps:** test the [Hello World example](../examples/basics/01-hello-world.md), learn [Testing](../guides/testing.md), or read [RPC Methods](../api-reference/rpc-methods.md). More fixes are in the [Troubleshooting guide](../docs/troubleshooting.md) and [FAQ](../troubleshooting/faq.md).
