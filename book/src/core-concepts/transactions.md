# Transactions

Every interaction with a Soroban contract — whether invoking a function or deploying a new contract — is submitted as a **Stellar transaction**.

---

## What a Transaction Contains

A Stellar transaction is an envelope that bundles:

| Field | Description |
|-------|-------------|
| **Source account** | The account paying the fee and providing the sequence number. |
| **Fee** | Maximum fee in stroops (1 XLM = 10 000 000 stroops). |
| **Sequence number** | Monotonically increasing per source account; prevents replay. |
| **Operations** | One or more operations. For contract calls, this is an `InvokeHostFunction` operation. |
| **Signatures** | Ed25519 signatures authorizing the source account and any `require_auth` calls. |
| **Soroban data** | Resource limits (CPU instructions, memory, ledger I/O) and footprint declarations. |

---

## InvokeHostFunction

Soroban contract calls use the `InvokeHostFunction` operation. It carries:

- The **contract ID** to invoke.
- The **function name** (a `Symbol`).
- The **arguments** (a list of `ScVal`).
- An **authorization tree** — entries covering each `require_auth` call inside the transaction.

The network validates the resource footprint before execution. Declaring a larger footprint than required costs more fees; declaring a smaller footprint than the contract actually uses causes the transaction to fail.

---

## Resource Limits

Protocol 21 introduced fine-grained resource metering:

| Resource | Limit per transaction |
|----------|-----------------------|
| CPU instructions | ~100M (varies by network) |
| Memory bytes | ~40 MB |
| Read ledger entries | 40 |
| Write ledger entries | 25 |
| Read bytes | 200 KB |
| Write bytes | 66 KB |
| Events | 8 KB total |
| Return value | 8 KB |

Contracts that approach these limits should batch work across multiple transactions or use cross-contract calls to split load.

---

## Transaction Submission Flow

```
Client                   RPC Node               Stellar Network
  │                          │                        │
  │── simulateTransaction ──>│                        │
  │<── resource estimates ───│                        │
  │                          │                        │
  │── sendTransaction ──────>│── submit to network ──>│
  │                          │                        │── execute contract
  │                          │                        │── update ledger
  │<── tx hash ─────────────│<── result ─────────────│
  │                          │                        │
  │── getTransaction ───────>│                        │
  │<── success/failure ─────│                        │
```

The recommended flow is:

1. **Simulate** — call `simulateTransaction` to get resource estimates and the authorization entries required.
2. **Sign** — sign the populated transaction (and any `require_auth` entries).
3. **Submit** — call `sendTransaction`.
4. **Poll** — call `getTransaction` until the status is `SUCCESS` or `FAILED`.

---

## Fees

Transaction fees have two components:

- **Inclusion fee** — a fixed fee bid to get the transaction included in a ledger. The network uses a fee market; set at least the minimum (100 stroops) but higher bids win under congestion.
- **Resource fee** — computed from the declared resource footprint. Simulation returns the exact resource fee.

Total fee = inclusion fee + resource fee.

Unused resource budget is **not** refunded; use simulation to right-size the footprint.

---

## Authorization Entries

When a contract calls `address.require_auth()`, the transaction must include an authorization entry for that address. Each entry specifies:

- The authorizing address.
- The contract and function being authorized.
- The arguments (to prevent replay of the same auth for a different call).
- An optional expiration ledger sequence.

The Stellar CLI and SDKs build these entries automatically. When writing tests, `env.mock_all_auths()` satisfies all `require_auth` calls without real signatures.

---

## Further Reading

- [Smart Contracts](./smart-contracts.md) — how contracts are structured
- [RPC Methods](../api-reference/rpc-methods.md) — `simulateTransaction`, `sendTransaction`, and more
- [Soroban developer docs](https://developers.stellar.org/docs/smart-contracts)
