# Pull Request Process

## 🎯 Ways to Contribute



## Changelog Entries

The changelog at [`CHANGELOG.md`](../../CHANGELOG.md) is the record learners consult
when an example they copied stops compiling, so treat it as user-facing
documentation, not bookkeeping.

**When an entry is required.** Any pull request that changes contract code —
anything under `examples/`, `shared/`, `templates/`, or `tests/`, or the root
`Cargo.toml` (which pins the workspace `soroban-sdk` version). The `changelog`
job in `.github/workflows/test.yml` fails the pull request otherwise; run the
check locally with:

```bash
./scripts/check-changelog.sh origin/main HEAD
```

Docs-only, book-only, and CI-only changes do not need an entry. If a change
genuinely cannot affect learners, put `[skip changelog]` in the PR title, and
expect reviewers to question it.

**Where the entry goes.** Under the `## [Unreleased]` section at the top of
`CHANGELOG.md`. Maintainers fold `[Unreleased]` into a dated section when they
merge, so never edit dated sections in a feature branch except to append a
follow-up line to the entry covering your change. SDK version bumps get their
own dated section; Dependabot opens the bump pull request without an entry, and
the merging maintainer adds the entry describing which examples needed code
changes and which deprecated APIs are still tolerated.

**How to write the entry.** Use the Keep a Changelog categories — `Added`,
`Changed`, `Deprecated`, `Removed`, `Fixed`, `Security` — plus `Known gaps` for
work that is deliberately left open. Each bullet states what changed, where
(path to the example or crate), and the pull request or issue number, for
example:

```markdown
### Fixed

- `simple-swap` allowance handling no longer skips the spender check
  (examples/defi/10-swap-liquidity, #1526).
```

**Breaking changes get migration steps.** If learner code that copied the old
example no longer compiles or behaves differently, say what they must change.
The SDK 28 entry is the model: it lists the concrete breakages (`symbol_short!`
length limit, `Symbol` no longer `Copy`, generated clients returning unit) and
the repair each one needs. A rename that changes paths includes an old-to-new
mapping table.

---
