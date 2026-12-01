# typos

> **Source code spell checker**

Finds and corrects spelling mistakes among source code:
- Fast enough to run on monorepos
- Low false positives so you can run on PRs

![Screenshot](./docs/screenshot.png)

[![codecov](https://codecov.io/gh/crate-ci/typos/branch/master/graph/badge.svg)](https://codecov.io/gh/crate-ci/typos)
[![Documentation](https://img.shields.io/badge/docs-master-blue.svg)][Documentation]
![License](https://img.shields.io/crates/l/typos.svg)
[![Crates Status](https://img.shields.io/crates/v/typos.svg)][Crates.io]

Dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE)

## Documentation

- [Installation](#install)
- [Getting Started](#getting-started)
  - [False Positives](#false-positives)
  - [Integrations](#integrations)
    - [GitHub Action](docs/github-action.md)
    - [pre-commit](docs/pre-commit.md)
    - [Custom](#custom)
  - [Debugging](#debugging)
- [Reference](docs/reference.md)
- [FAQ](#faq)
- [Comparison with other spell checkers](docs/comparison.md)
- [Projects using typos](https://github.com/crate-ci/typos/wiki)
- [Benchmarks](benchsuite/runs)
- [Design](docs/design.md)
- [Contribute](CONTRIBUTING.md)
- [CHANGELOG](CHANGELOG.md)

### Local Development

Run `make help` from the repository root for the common tasks (`make test`,
`make lint`, `make build`, `make book`, `make clean`). See
[CONTRIBUTING.md → Local Development](CONTRIBUTING.md#️-local-development).

## Install

[Download](https://github.com/crate-ci/typos/releases) a pre-built binary
(installable via [gh-install](https://github.com/crate-ci/gh-install)).

Or use rust to install:
```bash
cargo install typos-cli
```

Or use [Homebrew](https://brew.sh/) to install:
```bash
brew install typos-cli
```

Or use [Conda](https://conda.io/) to install:
```bash
conda install typos
```

Or use [Pacman](https://wiki.archlinux.org/title/pacman) to install:
```
sudo pacman -S typos
```

## Getting Started

Most commonly, you'll either want to see what typos are available with
```bash
typos
```

Or have them fixed
```bash
typos --write-changes
typos -w
```
If there is any ambiguity (multiple possible corrections), `typos` will just report it to the user and move on.

### False-positives

Sometimes, what looks like a typo is intentional, like with people's names, acronyms, or localized content.

To mark a word or an identifier (grouping of words) as valid, add it your [`_typos.toml`](docs/reference.md) by declaring itself as the valid spelling:
```toml
[default]
extend-ignore-identifiers-re = [
    # *sigh* this just isn't worth the cost of fixing
    "AttributeID.*Supress.*",
]

[default.extend-identifiers]
# *sigh* this just isn't worth the cost of fixing
AttributeIDSupressMenu = "AttributeIDSupressMenu"

[default.extend-words]
# Don't correct the surname "Teh"
teh = "teh"
```

For cases like localized content, you can disable spell checking of file contents while still checking the file name:
```toml
[type.po]
extend-glob = ["*.po"]
check-file = false
```
(run `typos --type-list` to see configured file types)

If you need some more flexibility, you can completely exclude some files from consideration:
```toml
[files]
extend-exclude = ["localized/*.po"]
```

### Integrations

- [GitHub Actions](docs/github-action.md)
- [pre-commit](docs/pre-commit.md)
- [🐊Putout Processor](https://github.com/putoutjs/putout-processor-typos)
- [Visual Studio Code](https://github.com/tekumara/typos-vscode)
- [typos-lsp (Language Server Protocol server)](https://github.com/tekumara/typos-vscode)

#### Custom

`typos` provides several building blocks for custom native integrations
- `-` reads from `stdin`, `--write-changes` will be written to `stdout`
- `--diff` to provide a diff
- `--format json` to get jsonlines with exit code 0 on no errors, code 2 on typos, anything else is an error.

Examples:
```bash
# Read file from stdin, write corrected version to stdout
typos - --write-changes
# Creates a diff of what would change
typos dir/file --diff
# Fully programmatic control
typos dir/file --format json
```

### Debugging

You can see what the effective config looks like by running
```bash
typos --dump-config -
```

You can then see how typos is processing your project with
```bash
typos --files
typos --identifiers
typos --words
```

If you need to dig in more, you can enable debug logging with `-v`

## FAQ

### Why was ... not corrected?

**Does the file show up in `typos --files`?**
If not, check your config with `typos --dump-config -`.
The `[files]` table controls how we walk files.
If you are using `files.extend-exclude`,
are you running into [#593](https://github.com/crate-ci/typos/issues/593)?
If you are using `files.ignore-vcs = true`,
is the file in your `.gitignore` but git tracks it anyways?
Prefer allowing the file explicitly (see [#909](https://github.com/crate-ci/typos/issues/909)).

**Does the identifier show up in `typos --identifiers` or the word show up in `typos --words`?**
If not, it might be subject to one of typos' heuristics for
detecting non-words (like hashes) or
unambiguous words (like words after a `\` escape).

### 📊 Community Health & Metrics
The weekly GitHub metrics track repository stars and forks, contributor activity, and issue and pull request activity. Definitions, snapshots, and collection details are linked below:

[![Coverage workflow](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/actions/workflows/coverage.yml/badge.svg)](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/actions/workflows/coverage.yml)
[![codecov](https://codecov.io/gh/Soroban-Cookbook/Soroban-Cookbook-/branch/main/graph/badge.svg)](./docs/coverage-dashboard.md)

| Resource | Description |
|---|---|
| [Monthly Community Call Calendar](https://raw.githubusercontent.com/Soroban-Cookbook/Soroban-Cookbook-/main/GOVERNANCE/monthly-community-call.ics) | Recurring first-Tuesday call at 16:00 UTC, with calendar reminders |
| [Governance](./GOVERNANCE/README.md) | How community calls are run and how to take part or propose changes |
| [Community Call Archive](./GOVERNANCE/notes/README.md) | Searchable notes, recordings, transcripts, and follow-up actions |
| [Project Showcase](./SHOWCASE.md) | 10+ real production Stellar/Soroban projects built with the cookbook, with case studies and tracking |
| [Ecosystem Partnerships](./docs/ecosystem-partnerships.md) | Partner projects, active collaborations, joint content, and the reciprocal cross-promotion model |
| [Formal Partnership Proposal](./docs/formal-partnership-proposal.md) | Partnership qualification criteria, benefits, MOU agreement template, and onboarding roadmap |
| [IDE & Tooling Integration](./docs/ide-integration.md) | Shared VS Code setup (extensions, tasks, debug, Soroban snippets), IntelliJ/RustRover setup, linting and testing tools |
| [Additional Wallet Support](./docs/additional-wallets.md) | Hana, LOBSTR, and Ledger adapter examples with tests, Stellar Wallets Kit, and a wallet comparison guide |
| [Deployment Best Practices](./docs/deployment-best-practices.md) | Pre-deployment checklist, network selection, monitoring setup, and upgrade strategies |
| [Featured Projects](./docs/featured-projects.md) | First 5 projects featured, each with a case study, runnable demo, developer interview, and promotion plan |
| [First Workshop](./docs/workshop-plan.md) | Plan for the first Soroban workshop: agenda, registration, delivery, and follow-up materials |
| [Coverage Dashboard](./docs/coverage-dashboard.md) | Test coverage per example with weekly history, regenerated every Monday |
| [Project Templates](./templates/) | Full-stack starter templates for Fungible Token, NFT Marketplace, and DAO dApps |
| [Bug Bounty Program](./docs/security-audit/bug-bounty.md) | Active responsible-disclosure program, scope, rewards, and private reporting channel |
| [Bug Bounty Launch Kit](./docs/security-audit/bug-bounty-launch.md) | Announcement draft, outreach plan, and launch record |
| [Community Dashboard](./docs/community-dashboard.md) | Weekly snapshots of stars, forks, contributors, issues, PRs, and response times |
| [Documentation Metrics](./docs/documentation-metrics.md) | Page views, search queries, popular content, and user path analysis |
| [Metric Definitions](./docs/community-metrics.md) | What we measure, how we collect it, and alert thresholds |
| [Recognition System](./docs/recognition-system.md) | How contribution activity earns contributor tier badges |
| [Iterable Mapping](./examples/intermediate/iterable-mapping/README.md) | Canonical enumeration pattern for key-value maps using a side list, with `keys(page)` and `values(page)` pagination helpers |
| [Community Call Infrastructure](./GOVERNANCE/infrastructure-setup.md) | Monthly call setup — Jitsi Meet, calendar, registration, and recording workflow |

The dashboards are updated automatically every Monday by GitHub Actions workflows.

### 🗣️ Office Hours

Recurring community office hours for questions, troubleshooting, and pairing on contributions.

| Detail | Info |
|---|---|
| **Schedule** | Biweekly, every other Thursday at 16:00 UTC (60 minutes) |
| **Platform** | Stellar Discord voice channel (join link posted in [GitHub Discussions](https://github.com/crate-ci/typos/discussions)) |
| **Calendar** | [Subscribe to the office hours calendar invite](https://github.com/crate-ci/typos/wiki/Office-Hours) |
| **Promotion** | Announced via GitHub Discussions, Discord, and social channels one week ahead |
| **Format** | Short topic/agenda intro, open Q&A, and a rotating deep-dive topic each session |
| **Notes & Recordings** | [Office Hours wiki](https://github.com/crate-ci/typos/wiki/Office-Hours) — agenda, notes, and video archive |

Have a question you'd like covered? Open a thread in [GitHub Discussions](https://github.com/crate-ci/typos/discussions) or drop it in the agenda before the session.


### Community Health
Community health reports will be published quarterly using the [report template](./docs/community-health-report-template.md). They cover participation, responsiveness, project trends, and follow-up actions, compare results with previous periods, and use aggregate public data to protect contributor privacy.

## Additional Resources
If it is showing up, likely `typos` doesn't know about it yet.

- [Soroban Documentation](https://developers.stellar.org/docs/smart-contracts)
- [Stellar Developer Portal](https://developers.stellar.org)
- [Soroban Rust SDK](https://github.com/stellar/rs-soroban-sdk)
- [Stellar Community Discord](https://discord.gg/stellardev)
- [Social Media Analytics](./docs/social-media-analytics.md) — Quarterly reporting process
`typos` maintains a list of known typo corrections to keep the false positive
count low so it can safely run unassisted.

This is in contrast to most spell checking UIs people use where there is a
known list of valid words.  In this case, the spell checker tries to guess your
intent by finding the closest-looking word.  It then has a gauge for when a
word isn't close enough and assumes you know best.  The user has the
opportunity to verify these corrections and explicitly allow or reject them.

For more on the trade offs of these approaches, see [Design](docs/design.md).

- To correct it locally, see also our [False Positives documentation](#false-positives).
- To contribute your correction, see [Contribute](CONTRIBUTING.md)

[Crates.io]: https://crates.io/crates/typos-cli
[Documentation]: https://docs.rs/typos
