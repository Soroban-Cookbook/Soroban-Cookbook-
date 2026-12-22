# Upgradeable Proxy: Implementation v1

The first implementation contract for the [Upgradeable Proxy](../README.md) example. It
provides `add` and `sub` with overflow and underflow checks. The proxy forwards calls to
whichever implementation address it is configured with, so this is the logic a caller
sees before the first upgrade.

## Relationship to the Parent Example

The parent example, `04-upgradeable-proxy`, does not depend on this crate. Its own
`src/implementation_v1.rs` module holds the v1 logic its tests use, and that module
also has an `increment` function. This crate is a standalone build of the v1 contract
with only `add` and `sub`.

## Public Functions

| Function | Purpose |
| --- | --- |
| `add(a, b)` | Returns `a + b`. Panics with `Overflow` on overflow. |
| `sub(a, b)` | Returns `a - b`. Panics with `Underflow` on underflow. |

## Tests

```bash
cargo test -p upgradeable-proxy-implementation-v1
```

The tests cover the results of both functions and the overflow and underflow failures.
