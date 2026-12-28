# Testing Requirements

## 🧪 Testing Requirements

Every change that touches contract logic needs test coverage before it merges. This section covers the commands you need day-to-day; for testing patterns, fixtures, and best practices, see the [Testing Guide](../../book/src/guides/testing.md) and [Testing Best Practices](../../book/src/docs/testing-best-practices.md).

### Running Tests

```bash
# Run everything in the workspace (what CI runs by default)
cargo test --workspace

# Run tests for a single example you're working on
cd examples/<category>/<example-name>
cargo test

# Run the fast smoke tests (critical paths, < 2 min; runs first in CI)
cargo test -p integration-tests --test smoke_tests

# Run the shared integration test suite
cargo test -p integration-tests

# Run the security-focused test suite
cargo test --package security-tests

# Run the audit-prep documentation consistency checks
cargo test -p docs-audit-tests
```

CI also runs `cargo fmt --all -- --check` and `cargo clippy --tests --lib -- -D warnings` — run both locally before opening a PR to avoid a red pipeline.

### Snapshot tests

Three pilot examples use [`insta`](https://insta.rs/) snapshots to lock down observable contract output: token return values (`examples/tokens/01-sep41-token`), proposal state after voting (`examples/governance/01-simple-voting`), and AMM reserves after an LP mint and swap (`examples/defi/02-constant-product-amm`). Committed `.snap` files live in `tests/snapshots/` (or `src/snapshots/` for inline test modules).

```bash
# Run the snapshot tests locally
cargo test -p sep41-token -p simple-voting -p constant-product-amm

# Install the review tool once, then inspect and accept/reject snapshot changes
cargo install cargo-insta
cargo insta review
```

CI runs these tests with `INSTA_UPDATE=no`, so a missing or changed snapshot fails the build. After an intentional behavior change, run `cargo insta review`, commit the accepted `.snap` files with the code change, and never commit `.snap.new` files. Keep snapshot inputs deterministic (fixed addresses, amounts, and ledger timestamps).

The repository's [pre-commit hooks](../../doc/pre-commit.md) run formatting and typo
checks before commits, then Clippy and integration tests before pushes. Install
both hooks during setup so these checks run automatically.

### Where to Add a Test

- **Example-level test** (`src/test.rs` or `tests/` inside the example crate): the default for any new or changed example. If the behavior only involves that one contract, it belongs here.
- **Shared integration test** (`tests/integration/`): for scenarios that span multiple contracts — cross-contract calls, multi-step workflows, or state coordination between examples. See `tests/integration/README.md` for existing patterns before adding a new one.
- **Security test** (`tests/security/`): for authorization bypass, reentrancy, and other security-relevant regressions. See `tests/security/README.md` for the threat models already covered.
- **Fuzz target** (`tests/fuzz/`): for property-based testing of parsing/serialization boundaries. Only needed when you're adding a new fuzzable surface, not for typical example changes.
- **Documentation consistency** (`tests/docs-audit/`): for checks that a maintained document (e.g. an audit-scope or checklist file) stays in sync with the filesystem it describes. See `tests/docs-audit/README.md`.

Run `cargo tarpaulin` locally if you want to check coverage before pushing. CI does not measure coverage.

### Mutation Testing

Coverage tells you which lines ran; it does not tell you the tests assert on the right things. For the security-critical examples (DeFi, tokens, governance) we run [`cargo-mutants`](https://mutants.rs), which flips operators, deletes function bodies, and otherwise perturbs the code to check that the test suite catches the change.

CI does not run mutation testing. Run it locally on the crates you change; aim for a mutation score of at least 70% on security-critical examples.

To run it locally:

```bash
cargo install cargo-mutants
./scripts/mutation-test.sh                          # all default packages
./scripts/mutation-test.sh constant-product-amm     # one package
MIN_MUTATION_SCORE=0.7 ./scripts/mutation-test.sh   # enforce a threshold
```

Results land in `mutants.out/<package>/outcomes.json` (per-mutant detail) and the script prints a per-package and overall score to stdout and `$GITHUB_STEP_SUMMARY`.

**Handling surviving mutants.** A mutant that survives means no test distinguishes the mutated code from the original. To fix it:

1. Reproduce the mutation locally (`cargo mutants -p <package> --test-package integration-tests --test-package security-tests --file <src-file>` narrows the search).
2. Add a test that asserts the correct behavior — typically in `tests/integration/` or `tests/security/` — and confirm the mutant is now caught.
3. If the mutant is genuinely equivalent (e.g. a redundant bounds check), document why in the test or an inline comment rather than weakening the assertion.

Surviving mutants found by the weekly run are filed as tracking issues labeled `enhancement` and `testing`.
