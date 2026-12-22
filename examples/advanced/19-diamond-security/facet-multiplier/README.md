# Facet Multiplier

A diamond facet that exposes one function, `multiply(caller, a, b)`, which returns `a * b`.

It is used by the [Diamond Security](../README.md) example (`19-diamond-security`), which
lists this crate as a dev-dependency and registers it as a facet in its tests. When the
diamond proxy's `add_facet` runs, it calls `support` on the facet first to confirm that
the facet exposes the functions being registered.

## Public Functions

| Function | Purpose |
| --- | --- |
| `init_multiplier(diamond)` | Stores the diamond proxy address. A second call returns `AlreadyInitialized`. |
| `support(functions)` | Returns `true` when the list contains `multiply`. |
| `multiply(caller, a, b)` | Returns `a * b`. `caller` must be the diamond proxy, otherwise `InvalidCaller`. Before `init_multiplier`, returns `NotInitialized`. |

## Tests

```bash
cargo test -p facet-multiplier
```

The tests cover one-time initialisation, the diamond-only caller check, the call before
initialisation, and `support`.
