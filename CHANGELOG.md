# Changelog

All notable changes to the Soroban Cookbook — example contracts, templates,
shared crates, tooling and documentation — are documented in this file.

The format is based on [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/).
Because the workspace crates are versioned independently (`0.1.0`) and learners
consume examples at a repository revision rather than through a crate release,
entries are grouped by date instead of by version number. SDK bumps get their
own dated entry so learners can find out exactly which `soroban-sdk` change
broke their copy of an example, and when.

See [CONTRIBUTING.md](CONTRIBUTING.md) ("Changelog Entries") for how to add
entries. CI fails pull requests that change contract code without touching this
file (see the `changelog` job in `.github/workflows/test.yml`); add
`[skip changelog]` to the PR title only for changes that genuinely cannot
affect learners, such as a CI-only refactor.

## [Unreleased]

### Added

- Expanded hello-world and authentication example test coverage for edge-case
  inputs and mocked signer authorization. These test-only additions do not
  change the example contract APIs.

- This changelog, plus the CI job that enforces changelog entries on
  contract-code changes, the matching checklist items in the pull request
  template and `docs/review-checklist.md`, and the "Changelog Entries" section
  in `CONTRIBUTING.md` (#1431). Historical entries below were reconstructed
  from git history starting at the `soroban-sdk` 26 → 28 migration; changes
  older than that are not recorded.

### Known gaps

- `templates/dao-governance-dapp` and `templates/token-dapp` still pin
  `soroban-sdk = "28.0.0-rc.1"` in their self-contained workspaces while the
  root workspace is on `30.0.0`. The two template workspaces are supposed to
  track the root SDK version; sync them and re-run their tests before the next
  template revision.
- Many examples still call the deprecated `Env::events().publish(...)`
  API. The workspace lint (`deprecated = "allow"` in `Cargo.toml`), the
  `#![allow(deprecated)]` attributes carried by roughly 280 example source
  files, and `-A deprecated` in CI keep them compiling. Migrating these call
  sites to the current events API is ongoing work.

## [2026-12-17]

### Fixed

- Repaired broken crates and tests across the workspace, fixed book links and
  formatting, and trimmed CI to the checks that matter (103 files touched)
  followed by a clippy cleanup pass, audit-config fixes, an NFT template
  payment fix, and a doc-test job (54 files touched).
- Required admin authorization in `BeaconManagement::initialize`
  (examples/advanced, #1348).

## [2026-11-30]

### Changed

- Root workspace `soroban-sdk` requirement bumped from `29.0.0` to `30.0.0`
  (Dependabot, #1530). No example source changes were required for this bump;
  deprecated `Events::publish` call sites kept compiling thanks to the
  workspace `deprecated = "allow"` lint.

### Added

- Snapshot (insta) test coverage for the pilot example crates `sep41-token`,
  `simple-voting`, and `constant-product-amm` (#1527).

## [2026-11-25]

### Added

- Multi-contract testing example under `examples/intermediate` (#1492, #1524).
- Re-measured gas benchmarks recorded against SDK `28.0.0` resource costs
  (#1528). Note the workspace had already moved to SDK 29 by then, so treat
  these numbers as SDK-28 baselines.

### Fixed

- Example correctness batch: `simple-swap` allowance handling, vote counter
  overflow, timelock maximum delay, and royalty overflow (#1526).

## [2026-11-20]

### Added

- Off-chain signature verification example (#1451).

## [2026-10-21]

### Fixed

- Corrected stale `soroban-sdk` version comments in `Cargo.toml` that still
  referenced `28.0.0-rc.1` after the 29 bump.

## [2026-10-13]

### Changed

- Root workspace `soroban-sdk` requirement bumped from `28.0.0-rc.1` to
  `29.0.0` (Dependabot). Follow-up repairs fixed broken crates and stale tests
  across 75 files and applied rustfmt, because several examples no longer
  compiled or tested cleanly against SDK 29.

## [2026-09-30]

### Fixed

- Repaired contracts that no longer compiled against SDK 28. The concrete
  breakages learners hit with this migration:
  - `symbol_short!` literals longer than 9 characters are rejected; several
    symbols in `advanced/16-hierarchical-access-control` were shortened.
  - `Symbol` is not `Copy`; call sites that moved a `Symbol` into an event
    topic tuple and then reused it in the payload must clone it
    (`tokens/02-minting-strategies`).
  - Contract structs declared inside a function body no longer resolve under
    `#[contractimpl]`; the dummy targets in
    `governance/06-timelock-governance` were hoisted to module scope, and
    result assertions switched to `matches!` where calls return `Val`.
  - Tests that compared generated client calls against `Ok(())` must drop the
    assertion because the generated clients return unit
    (`intermediate/02-role-based-access-control`).

## [2026-09-28]

### Changed

- Renamed eight `examples/advanced` directories that collided on the `05-`
  prefix so each example has a unique identifier (#1099, PR #1209):

  | Old path | New path |
  |---|---|
  | `05-batch-transfer` | `20-batch-transfer` |
  | `05-bridge-security` | `17-bridge-security` |
  | `05-diamond-facets` | `18-diamond-facets` |
  | `05-diamond-security` | `19-diamond-security` |
  | `05-hierarchical-access-control` | `16-hierarchical-access-control` |
  | `05-merkle-proof` (set) | `21-merkle-proofs` |
  | `05-reentrancy-guard` | `15-reentrancy-guard` |

  Workspace membership, docs, and cross-references were updated, and the
  numbering scheme is explained in `examples/advanced/README.md`.

  **Breaking for learners:** update any external references to these example
  paths using the mapping above.

## [2026-08-31]

### Changed

- Root workspace `soroban-sdk` requirement bumped from `26.0.0-rc.1` to
  `28.0.0-rc.1` (Dependabot; skips the 27 line). This jump skipped a major
  version and left parts of the workspace temporarily broken — the repairs
  recorded under [2026-09-30] and [2026-10-13] are the visible fallout. If you
  maintain a copy of a cookbook example on SDK 26, expect the
  `symbol_short!` length limit, `Symbol`'s lack of `Copy`, and the generated
  client return-type changes listed there.
