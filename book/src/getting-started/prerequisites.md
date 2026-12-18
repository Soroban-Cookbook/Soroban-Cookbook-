# Prerequisites

Before you install the Soroban toolchain, make sure the following are in place.

---

## Operating System

Soroban development is supported on:

| OS | Status |
|----|--------|
| Linux (Ubuntu 20.04+) | ✅ Fully supported |
| macOS (12 Monterey+) | ✅ Fully supported — see the [macOS Setup Guide](../guides/macos-setup.md) |
| Windows (WSL2) | ✅ Supported via WSL2 — native Windows is not recommended |

---

## Required Software

### Rust toolchain

Rust **1.74 or later** is required. The recommended way to install Rust is via `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

A `rust-toolchain.toml` at the workspace root pins the exact version used by this cookbook's CI. Running any `cargo` command inside the workspace will automatically install that toolchain if it is missing.

### Git

```bash
# Ubuntu / Debian
sudo apt install git

# macOS (via Homebrew)
brew install git
```

### C linker (Linux only)

A system C linker is required to link test binaries:

```bash
# Ubuntu / Debian
sudo apt install build-essential
```

---

## Optional but Recommended

| Tool | Purpose |
|------|---------|
| `jq` | Pretty-print JSON output from `stellar contract invoke` |
| `binaryen` (`wasm-opt`) | Optimize compiled WASM binaries for size |
| Docker | Run a local Stellar network via [Stellar Quickstart](https://github.com/stellar/quickstart) |

---

## Network Access

The examples that target **Testnet** require outbound HTTPS access to:

- `https://horizon-testnet.stellar.org` — Horizon API
- `https://soroban-testnet.stellar.org` — Soroban RPC
- `https://friendbot.stellar.org` — Testnet faucet

No special accounts or API keys are needed for testnet.

---

## Next Step

Once all prerequisites are met, continue to [Installation](./installation.md) to set up the Stellar CLI and build your first contract.
