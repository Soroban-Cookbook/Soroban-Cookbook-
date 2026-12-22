# Advanced Examples

Complex protocols & optimizations for production systems.

## Upgradeability Sequence

Follow these examples in order, from a single implementation pointer to fleet
management and lower-level WASM and storage upgrade techniques:

1. [Upgradeable Proxy](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/04-upgradeable-proxy/) — one proxy with proxy-owned state; no beacon or upgrade-governance workflow.
2. [Proxy Admin Controls](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/31-proxy-admin/) — timelock, cancellation, and pause controls; no call forwarding or beacon.
3. [Beacon Proxy](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/02-beacon-proxy/) — multiple proxies can share one implementation through a beacon; no fleet factory.
4. [Beacon Proxy Factory](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/23-beacon-proxy-factory/) — deploy and track a fleet sharing one beacon; no independent named-beacon registry.

> **Beacon Proxy vs. Beacon Proxy Factory:** Use the single [Beacon Proxy](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/02-beacon-proxy/) example when you need one or a few proxies managed manually. Use the [Beacon Proxy Factory](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/23-beacon-proxy-factory/) when you need to deploy and track a fleet of proxies that share one beacon. The two examples implement overlapping delegation logic; bug fixes to one should be mirrored in the other.

| Aspect | Beacon Proxy (02) | Beacon Proxy Factory (23) |
|---|---|---|
| Number of proxies | One or a few, created manually | Many, deployed on demand |
| Proxy lifecycle | Caller-managed | Factory-tracked |
| Shared implementation | Via a single beacon | Via a single beacon |
| Typical use case | Simple shared-logic upgrades | Fleet deployment and management |
| Overlap | Delegation logic | Delegation logic (see 02) |
5. [Beacon Management](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/37-beacon-management/) — version and roll back multiple named beacons; no proxy deployment or call forwarding.
6. [Upgrade Patterns](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/07-upgrade-patterns/) — direct WASM upgrades, schema migration, and initialization guards; not a proxy or beacon system.

## 📋 Examples

### [01-multi-party-auth](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/01-multi-party-auth)
**Advanced multi-party authorization** beyond simple multisig.

**Key Concepts:**
- Dynamic signer lists
- Weighted voting
- Time-bound approvals

---

### [02-timelock](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/02-timelock)
**Delayed execution** for governance & security.

---

### [34-state-channel-disputes](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/34-state-channel-disputes)
**State channel dispute resolution** with challenge submission, response mechanics, timeout handling, and fraud proofs.

**Key Concepts:**
- Challenge window & dispute deadlines
- Sequence-based state updates
- Fraud proof slashing mechanisms

---

### [30-permit-pattern](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/30-permit-pattern)
**Permit-based approvals** with signature-backed authorization and deadline enforcement.

**Key Concepts:**
- Off-chain authorization envelopes
- Permit-based allowance setup
- Deadline validation and expiry handling

**Key Concepts:**
- Ledger-timestamp gates
- Queue-based execution
- Emergency overrides

**Quick Code:**
```rust
if env.ledger().timestamp() < unlock_time {
    return Err(Error::TimeLocked);
}
```

---

### [03-oracle-pattern](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/03-oracle-pattern)
**Single-source oracle** with authorized submission and freshness validation.

**Key Concepts:**
- Authorized data updater
- Ledger-timestamp freshness checks
- Strict (fail-on-stale) vs raw getters
- Updater rotation by admin

**Quick Code:**
```rust
// Submit data (authorized updater only)
client.submit(&updater, &42_i128);
// Query with freshness guard
let value = client.get_value_strict(); // errors if stale
```

---

### [38-diamond-pattern](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/38-diamond-pattern) ⭐ Canonical
**Diamond Pattern (EIP-2535)** — Full implementation with dynamic diamond-cut operations and diamond-loupe introspection.

**Key Concepts:**
- Diamond storage pattern with namespaced `DataKey` enum
- Facet registry with Add/Replace/Remove operations
- Function selector mapping with runtime registration
- Fallback dispatch mechanism via loupe introspection
- Complete diamond-loupe API for on-chain discovery

### [19-diamond-security](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/19-diamond-security)
**Secure Multi-Facet Proxy (Diamond)** with access controls, upgrade safety, and isolated namespaced storage.

**Key Concepts:**
- Access control per facet (restricting direct execution to proxy)
- Pre-flight interface verification before facet registration
- Namespaced storage API to prevent storage collisions
- Upgrade safeguards with duplicate detection

### [05-diamond-facets](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/18-diamond-facets/)
**Diamond Facets** — Router orchestration patterns demonstrating inter-facet communication.

**Key Concepts:**
- Atomic cross-facet operations (e.g., mint + register metadata)
- Router coordination of multiple facets in single transactions
- Facet interface patterns with typed clients
- Storage isolation with distinct DataKey prefixes per facet

### [11-version-registry](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/11-version-registry)
**Contract version tracking** with history and rollback support.

**Key Concepts:**
- Version registration with metadata
- Per-contract version history
- Admin-controlled rollback

---

### [39-batch-operations](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/39-batch-operations)
**Batch operations** with atomic and partial execution.

**Key Concepts:**
- Batch call interface
- Atomic execution with rollback
- Partial execution mode

---

### [09-storage-optimization](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/09-storage-optimization)
**Storage optimization** patterns for efficient contracts.

**Key Concepts:**
- Packed storage (grouping fields)
- Lazy loading patterns
- Batch operations

---

### [14-bridge-validators](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/14-bridge-validators)
**Bridge validator registry** with multi-signature threshold verification for cross-chain bridges.

**Key Concepts:**
- Multi-signature validation
- Validator registry with rotation
- Slashing mechanism

---

### [15-oracle-integration](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/15-oracle-integration)
**Asynchronous oracle request/response** pattern with secure callbacks and data validation.

**Key Concepts:**
- Off-chain data requests
- Authenticated callbacks
- Timestamp and freshness validation

---

### [44-off-chain-signatures](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/tree/main/examples/advanced/44-off-chain-signatures)
**Off-chain signature verification** for non-Stellar keys ([guide](./off-chain-signatures.md)).

**Key Concepts:**
- `ed25519_verify` over a SHA-256 digest
- Ethereum signatures via `secp256k1_recover` + address comparison
- Domain separators and nonces against replay

---

**[More coming...]** Factories, bonding curves, merkle proofs.

## ⚠️ Warning
Advanced patterns increase complexity - audit thoroughly!

## Prerequisites
- [Basics](./basics.md), [Intermediate](./intermediate.md)

## Next: [DeFi](./defi.md)