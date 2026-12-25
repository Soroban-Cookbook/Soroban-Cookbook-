# Installation

This page walks you through installing everything needed to build and test Soroban smart contracts.

---

## Prerequisites

Ensure you have completed the [Prerequisites](./prerequisites.md) page before continuing.

---

## 1. Install Rust

Soroban contracts compile to WebAssembly (WASM), so you need a recent stable Rust toolchain.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

After installation, reload your shell and verify:

```bash
rustc --version   # should print rustc 1.74.0 or later
```

### Add the WASM target

```bash
rustup target add wasm32-unknown-unknown
```

---

## 2. Install the Stellar CLI

The Stellar CLI (`stellar`) is the primary tool for building, deploying, and invoking Soroban contracts.

```bash
cargo install --locked stellar-cli
```

Verify the installation:

```bash
stellar --version
```

---

## 3. Configure a Testnet Identity

Generate a key pair and fund it on testnet using Friendbot:

```bash
stellar keys generate alice --network testnet
stellar keys fund alice --network testnet
```

Confirm the account exists:

```bash
stellar keys address alice
```

---

## 4. Build a Contract

Navigate to any example directory and run:

```bash
stellar contract build
# or equivalently:
cargo build --target wasm32-unknown-unknown --release
```

The compiled WASM binary is placed in `target/wasm32-unknown-unknown/release/`.

---

## 5. Deploy a Contract

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/my_contract.wasm \
  --source alice \
  --network testnet
```

The command prints the contract ID on success. Store it in an environment variable for further invocations:

```bash
export CONTRACT_ID="<printed-contract-id>"
```

---

## 6. Invoke a Contract Function

```bash
stellar contract invoke \
  --id $CONTRACT_ID \
  --source alice \
  --network testnet \
  -- \
  hello \
  --to "World"
```

---

## Troubleshooting

If you run into errors, see the [Troubleshooting Guide](../docs/troubleshooting.md) for common build, test, and deployment issues.
