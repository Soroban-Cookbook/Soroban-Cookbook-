# Contract Registry Example

This example implements a small on-chain contract registry for discovery and metadata lookup.

Features:
- Store `name`, `category`, `version`, and `address` for registered contracts.
- Index names by category and expose query APIs for off-chain tooling.

Example usage (client calls):

- `register(name, category, version, address)` — register an entry.
- `get_by_name(name)` — retrieve metadata for a name.
- `list_by_category(category)` — returns a `Vec<Symbol>` of names in that category.
- `list_categories()` — list known categories.

See `src/lib.rs` and `src/test.rs` for implementation and tests.

Additional query/cleanup APIs (added as part of the #771 wave):

- `count()` — total registered entries, for paging off-chain tooling.
- `deregister(name)` — remove an entry and its category-index membership.

## Running the tests

```bash
cargo test -p contract-registry
```

The tests cover registering and querying entries, duplicate registration rejection, count tracking, deregistration with category-index updates, and unknown-entry errors.
