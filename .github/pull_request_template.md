## Description

<!-- Provide a clear and concise description of your changes -->

<!-- Please read our Code of Conduct: https://github.com/Soroban-Cookbook/Soroban-Cookbook-/blob/main/CODE_OF_CONDUCT.md -->

## Type of Change

- [ ] Bug fix (non-breaking change which fixes an issue)
- [ ] New feature (non-breaking change which adds functionality)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update
- [ ] New example or improvement to existing example
- [ ] Infrastructure/tooling change
- [ ] Code cleanup or refactoring

## Related Issues

<!-- Link to related issues using keywords like "Closes", "Fixes", or "Resolves" -->

Closes #

## Changes Made

<!-- List the specific changes you made -->

-
-
-

## Testing

<!-- Describe how you tested your changes -->

### Test Steps

1.
2.
3.

### Test Results

<!-- Paste relevant test output or screenshots -->

```bash
# Example: cargo test output
```

## Checklist

> For the full reviewer guide see [docs/review-checklist.md](../docs/review-checklist.md).

### Correctness
- [ ] The change does what the PR description says it does
- [ ] Edge cases are handled (empty collections, zero amounts, maximum values)
- [ ] No partial storage writes are left on error paths

### Security
- [ ] `env.require_auth()` / `env.require_auth_for_args()` is present on every privileged entry point
- [ ] Caller-supplied addresses are validated before use
- [ ] Re-entrancy is not possible or is guarded
- [ ] No `unwrap()` / `expect()` in contract code paths
- [ ] No secrets or private keys committed to the repository
- [ ] New dependencies are from known, audited crates

### Performance
- [ ] Hot paths avoid unnecessary storage reads
- [ ] `Map` / `Vec` sizes are bounded or documented
- [ ] No cross-contract calls inside unbounded loops

### Code Quality
- [ ] My code follows the style guidelines of this project
- [ ] I have performed a self-review of my own code
- [ ] I have commented my code, particularly in hard-to-understand areas
- [ ] All contracts use `#![no_std]`
- [ ] Custom errors use `#[contracterror]` where applicable

### Testing
- [ ] I have added tests that prove my fix is effective or that my feature works
- [ ] New and existing unit tests pass locally with my changes
- [ ] Integration tests are included for multi-contract interactions (if applicable)
- [ ] Security-sensitive paths have a test in `tests/security/` (if applicable)
- [ ] Test coverage for changed crates is ≥ 90% (`cargo tarpaulin --package <crate>`)

### Documentation
- [ ] I have made corresponding changes to the documentation
- [ ] I have added an entry under `[Unreleased]` in [CHANGELOG.md](../CHANGELOG.md) because this PR changes contract code (`examples/`, `shared/`, `templates/`, `tests/`, or the workspace `Cargo.toml`), or the change is docs/CI-only so no entry is needed
- [ ] I have updated the main README.md if needed
- [ ] I have added/updated the example's README.md (if this is a new/modified example)
- [ ] I have updated `book/src/SUMMARY.md` if adding new content to the book
- [ ] `cd book && mdbook build` succeeds without config errors
- [ ] An ADR has been opened or referenced if an architectural decision was made

### Pre-submission Validation
- [ ] Code formatting passes: `cargo fmt --all --check`
- [ ] Linting passes with no warnings: `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- [ ] All tests pass: `cargo test --workspace --all-features`
- [ ] WASM build succeeds: `cargo build --workspace --target wasm32-unknown-unknown --release`

### Breaking Changes
- [ ] Breaking changes are documented in this PR description under a **Breaking Changes** heading (or N/A)
- [ ] Breaking changes are also recorded in [CHANGELOG.md](../CHANGELOG.md) under the relevant dated section with the migration step learners must take (or N/A)
- [ ] Public API changes in `shared/` have consumers updated across the workspace (or N/A)

### Other
- [ ] Any dependent changes have been merged and published
- [ ] I have read the [CONTRIBUTING.md](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/blob/main/CONTRIBUTING.md) guidelines

## Additional Notes

<!-- Any additional information, context, or screenshots -->

## Screenshots (if applicable)

<!-- Add screenshots to help explain your changes -->
