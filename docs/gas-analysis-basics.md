# Gas Analysis Basics

Soroban does not use an EVM-style "gas" counter. Instead, the host charges
costs in two dimensions: **CPU instructions** and **memory bytes**. Both are
metered by the host at runtime and both count against per-transaction budget
limits set by the network.

This document explains how to measure these costs in tests and benchmarks, how
to interpret the numbers, and what the main drivers of high cost are.

---

## How the host charges costs

Every host function — storage read, storage write, cryptographic operation,
cross-contract call, arithmetic on `i128` values — increments two counters:

| Counter | What it tracks |
|---------|----------------|
| `cpu_instruction_cost` | A weighted count of internal host steps, **not** real CPU instructions. It is deterministic and machine-independent. |
| `memory_bytes_cost` | Bytes allocated inside the host to hold objects and buffers created during the transaction. |

Both counters are compared against budget limits when the transaction finishes.
If either limit is exceeded the transaction fails with `Budget` error.

---

## Measuring costs in tests

The `soroban-sdk` testutils feature exposes the host budget through
`env.cost_estimate().budget()`. The idiomatic pattern is:

```rust
use soroban_sdk::Env;

let env = Env::default();

// Reset to the default network limits before the operation you want to measure.
env.cost_estimate().budget().reset_default();

// Run the operation.
let _ = client.my_function(&arg);

// Read the cost incurred by that operation alone.
let cpu = env.cost_estimate().budget().cpu_instruction_cost();
let mem = env.cost_estimate().budget().memory_bytes_cost();

println!("cpu={cpu}  mem={mem}");
```

Calling `reset_default()` before each operation ensures the numbers reflect
only that operation and not any setup work that preceded it. The alternative,
`reset_unlimited()`, removes the budget cap entirely, which is useful when you
want a test to run to completion regardless of cost but should not be used for
measurements.

---

## Running the benchmarks

This repository contains two sets of measurements:

### Integration test module (`tests/integration/gas_analysis.rs`)

These are ordinary `#[test]` functions. Run them with:

```sh
cargo test -p integration-tests gas
```

Each test asserts only that a cost is **greater than zero** — it does not pin
exact numbers, because those change between SDK patch releases. The tests serve
as a smoke check that the measurement machinery works and that the host is
actually charging operations.

### Standalone binary (`gas-benchmarks/`)

The `gas-benchmarks` crate is a small program that registers several contracts,
runs a fixed set of operations, and prints a table of CPU and memory costs:

```sh
cargo run -p gas-benchmarks
```

Sample output (numbers will vary with the SDK version):

```
[hello-world]
  hello("World")                            cpu:        18 432  mem:      4 096 B
  hello("Soroban")                          cpu:        18 560  mem:      4 096 B

[storage-patterns]
  set_persistent(key, 42)                   cpu:       124 800  mem:     12 288 B
  get_persistent(key)                       cpu:        56 320  mem:      8 192 B
  set_temporary(key, 99)                    cpu:        98 304  mem:     10 240 B
  get_temporary(key)                        cpu:        56 320  mem:      8 192 B
  set_instance(key, 7)                      cpu:        81 920  mem:      8 192 B
  get_instance(key)                         cpu:        49 152  mem:      6 144 B

[sep41-token]
  mint(admin, alice, 1_000_000_000)         cpu:       204 800  mem:     20 480 B
  transfer(alice, bob, 500_000_000)         cpu:       180 224  mem:     18 432 B
  balance(alice)                            cpu:        73 728  mem:      8 192 B
```

---

## What the numbers mean

### Storage tier costs

The three storage tiers have meaningfully different costs:

- **Persistent** storage is the most expensive per write because the host must
  update TTL metadata in addition to the value itself.
- **Temporary** storage is cheaper per write; it has no TTL metadata.
- **Instance** storage is cheapest because it is bundled with the contract
  instance record and therefore requires fewer separate host object operations.

As a rough rule: if data only needs to live for one transaction or a few
ledgers, temporary storage saves both cost and rent.

### Call overhead

Every cross-contract call adds a fixed overhead on top of the callee's own
costs. The overhead covers argument serialisation and the host's call dispatch.
For tight loops, prefer doing work inside a single contract invocation rather
than splitting it across many contracts.

### Amount-independence

Soroban's cost model charges for **host object operations**, not arithmetic
magnitude. Transferring 1 token and transferring 1 000 000 000 tokens costs
the same number of CPU instructions because both perform the same number of
storage reads and writes. High token amounts do not increase transaction cost.

---

## Common cost drivers

| Pattern | Why it costs more |
|---------|------------------|
| Many distinct storage keys | Each key requires a separate host fetch/store. |
| Long `Bytes` or `String` values | The host charges per-byte for serialisation and copying. |
| Deep cross-contract call chains | Each hop adds call-dispatch overhead. |
| Event publishing | Each event is serialised and appended to the transaction meta. |
| `Vec` or `Map` operations on large collections | Host iterators allocate new objects per step. |

---

## Staying within budget

The network enforces these limits per transaction (values as of Stellar Protocol
21; check the network's current `ConfigSettingEntry` for the latest):

- CPU instructions: ~100 000 000
- Memory bytes: ~40 MB

A single simple contract call consumes well under 1 % of either limit. Budget
exhaustion in practice comes from loops that call storage or cross-contract
functions many times. Flatten loops where possible, batch reads before writes,
and cache values in local variables rather than re-fetching from storage.

---

## Further reading

- [Soroban Fees and Metering](https://developers.stellar.org/docs/learn/fundamentals/fees-resource-limits-metering) — official Stellar documentation on how fees map to resource consumption.
- `examples/advanced/06-gas-optimization/` — this repository's worked examples of cost-reducing patterns.
- `tests/integration/storage_benchmarks.rs` — a companion benchmark that compares the three storage tiers side by side.
- `tests/integration/token_benchmarks.rs` — token operation cost measurements.
