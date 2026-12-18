# Diamond Security

This example demonstrates a security-hardened variant of the Diamond Pattern. Where the [canonical Diamond Pattern](../../38-diamond-pattern.md) focuses on upgrade mechanics, this variant focuses on the security controls that every production diamond deployment needs.

**Location:** `examples/advanced/05-diamond-security/`

---

## What This Example Covers

| Topic | Description |
|-------|-------------|
| Per-facet access control | Different roles can call different facets. |
| Interface verification | A facet is rejected if its function selectors conflict with existing ones. |
| Storage collision prevention | Each facet uses a namespaced storage key prefix. |
| Upgrade guards | Facet additions/replacements require timelock and multi-sig approval. |
| Emergency pause | A single pause call freezes all facets simultaneously. |

---

## Background: The Diamond Pattern

The Diamond Pattern (originally EIP-2535 on Ethereum) splits a contract's logic across multiple *facet* contracts. A *diamond proxy* routes incoming calls to the appropriate facet using a function-selector dispatch table:

```
Caller ──► Diamond Proxy ──► dispatch table ──► Facet A (transfer, approve)
                                            ──► Facet B (mint, burn)
                                            ──► Facet C (governance)
```

This enables:
- Upgrading a subset of functions without touching unrelated ones.
- Contracts larger than the single-contract WASM limit.
- Modular authorization (Facet B's mint is controlled separately from Facet A's transfer).

---

## Security Concerns Specific to Diamonds

### 1. Selector Collisions

Two facets that expose the same function selector would create non-deterministic dispatch. This example validates selectors on every `diamond_cut` operation:

```rust
fn add_facet(env: &Env, facet: &Address, selectors: &Vec<Symbol>) {
    for sel in selectors.iter() {
        if facet_registry_has(env, &sel) {
            panic!("selector collision: {:?}", sel);
        }
        facet_registry_set(env, &sel, facet);
    }
}
```

### 2. Storage Collisions

Each facet must own a distinct key namespace. This example uses a per-facet prefix:

```rust
#[contracttype]
pub enum DataKey {
    // Facet A namespace
    FacetABalance(Address),
    // Facet B namespace
    FacetBMintAllowance(Address),
}
```

Never share storage keys between facets.

### 3. Unauthorized Upgrades

A `diamond_cut` that swaps a facet is a privileged operation. This example requires:

1. A multi-sig approval (M-of-N signers from the upgrade committee).
2. A timelock delay (minimum 48 hours) between queuing and executing.
3. An event emitted at both queue time and execution time.

```rust
pub fn queue_upgrade(env: Env, proposer: Address, cut: DiamondCut) {
    proposer.require_auth();
    require_upgrade_committee(&env, &proposer);

    let execute_after = env.ledger().timestamp() + UPGRADE_DELAY_SECONDS;
    env.storage().persistent().set(&DataKey::PendingCut, &(cut, execute_after));
    env.events().publish((symbol_short!("cut_q"),), execute_after);
}

pub fn execute_upgrade(env: Env, executor: Address) {
    executor.require_auth();
    let (cut, execute_after) = env.storage().persistent()
        .get::<_, (DiamondCut, u64)>(&DataKey::PendingCut)
        .expect("no pending cut");

    if env.ledger().timestamp() < execute_after {
        panic!("timelock not elapsed");
    }
    apply_cut(&env, &cut);
    env.storage().persistent().remove(&DataKey::PendingCut);
    env.events().publish((symbol_short!("cut_ok"),), ());
}
```

### 4. Emergency Pause

A single global pause flag in instance storage suspends all facets. The pause authority is a separate key from the upgrade committee:

```rust
pub fn pause(env: Env, pauser: Address) {
    pauser.require_auth();
    require_pauser_role(&env, &pauser);
    env.storage().instance().set(&DataKey::Paused, &true);
    env.events().publish((symbol_short!("paused"),), ());
}

fn require_unpaused(env: &Env) {
    let paused: bool = env.storage().instance().get(&DataKey::Paused).unwrap_or(false);
    if paused {
        panic!("contract is paused");
    }
}
```

---

## Comparison with Other Diamond Examples

| Example | Focus |
|---------|-------|
| [38-diamond-pattern](../../38-diamond-pattern.md) | Canonical diamond-cut and loupe operations |
| [19-diamond-security](../../19-diamond-security.md) | This example — security controls |
| [18-diamond-facets](../../18-diamond-facets.md) | Router orchestration, cross-facet atomic ops |

---

## Running the Tests

```bash
cd examples/advanced/05-diamond-security
cargo test
```

---

## Further Reading

- [Diamond Pattern (canonical)](../../38-diamond-pattern.md)
- [Advanced Patterns Guide](../../../../docs/advanced-patterns.md) — §7 covers the Diamond Pattern in depth
- [Architecture Guide](../../../../docs/architecture-guide.md) — upgradability strategies
- [ADR-006: Guard Contract Upgrades](../../../../book/src/adr/006-guard-contract-upgrades.md)
