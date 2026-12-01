# Architecture Decision Records

This section contains Architecture Decision Records (ADRs) for the Soroban Cookbook project.

ADRs document significant architectural and design decisions — the context that led to them, the decision itself, and the consequences. They live in version control alongside the code so the reasoning is never lost.

## What is an ADR?

An ADR is a short document that captures a single architectural decision. Each ADR describes:

- **Context** — the situation and constraints that made a decision necessary
- **Decision** — what was decided and why
- **Consequences** — what becomes easier, harder, or different as a result

ADRs are immutable once accepted. If a decision changes, a new ADR is written to supersede the old one. This preserves the full history of how the project evolved.

## Index

| ADR | Title | Status |
| --- | ----- | ------ |
| [ADR-001](./001-record-architecture-decisions.md) | Record Architecture Decisions | Accepted |
| [ADR-002](./002-workspace-structure.md) | Organize Contracts in a Cargo Workspace | Proposed |
| [ADR-003](./003-testing-approach.md) | Test Contracts at Multiple Levels | Proposed |
| [ADR-004](./004-ci-cd.md) | Validate Changes with GitHub Actions | Proposed |
| [ADR-005](./005-documentation-publishing.md) | Publish Documentation with mdBook | Proposed |
| [ADR-002](./002-rust-version.md) | Rust Version | Accepted |
| [ADR-003](./003-soroban-sdk-version.md) | Soroban SDK Version | Accepted |
| [ADR-004](./004-testing-framework.md) | Testing Framework | Accepted |
| [ADR-005](./005-documentation-platform.md) | Documentation Platform | Accepted |

| [ADR-002](./002-select-storage-tier.md) | Select Storage Tier by Lifetime | Proposed |
| [ADR-003](./003-stable-storage-keys-and-ttl.md) | Keep Storage Keys Stable and Manage TTL Explicitly | Proposed |
| [ADR-004](./004-authenticate-before-state-changes.md) | Authenticate Before Protected State Changes | Proposed |
| [ADR-005](./005-use-least-privilege-access-control.md) | Use Least-Privilege Access Control | Proposed |
| [ADR-006](./006-guard-contract-upgrades.md) | Guard Contract Code Upgrades | Proposed |
| [ADR-007](./007-version-state-migrations.md) | Version and Migrate Persistent State Explicitly | Proposed |
| [ADR-008](./008-mdbook-documentation-platform.md) | Use mdBook for Documentation | Accepted |
| [ADR-009](./009-workspace-structure-and-ci-exclusion.md) | Workspace Structure and CI Exclusion Mechanism | Accepted |
| [ADR-010](./010-sdk-version-migration-strategy.md) | Soroban SDK Version Migration Strategy | Accepted |
| [ADR-011](./011-code-coverage-toolchain.md) | Code Coverage Toolchain (tarpaulin + Codecov) | Accepted |
| [ADR-012](./012-example-naming-convention.md) | Example Naming Convention (Numeric Prefixes) | Accepted |

## Creating a New ADR

1. Copy [`template.md`](./template.md) to a new file named `NNN-short-title.md` (e.g. `002-workspace-structure.md`)
2. Fill in all sections — context, decision, and consequences
3. Set the status to `Proposed`
4. Open a PR; once merged and agreed upon, update the status to `Accepted`
5. Add the new ADR to the index table above and in [`docs/adr/README.md`](./README.md)

## ADR Statuses

| Status | Meaning |
| ------ | ------- |
| `Proposed` | Under discussion, not yet decided |
| `Accepted` | Decision made and in effect |
| `Deprecated` | No longer relevant but kept for history |
| `Superseded by ADR-NNN` | Replaced by a newer decision |

## Further Reading

- [Michael Nygard's original ADR article](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions)
- [ADR GitHub organization](https://adr.github.io/)
