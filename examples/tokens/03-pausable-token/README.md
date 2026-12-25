# Pausable Token

A SEP-41-style fungible token with admin-controlled pause and unpause. While paused, transfers, approvals, minting, and burning are rejected while read-only queries remain available.

## Build and test

```bash
cargo test -p pausable-token
```
