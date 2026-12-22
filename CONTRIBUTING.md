# Contributing to Soroban-Cookbook

> 🎉 **Phase 8 (Community & Ecosystem) Complete!** See our [Phase 8 Completion Report](./docs/archive/PHASE_8_COMPLETION_REPORT.md) and join the celebration event!

Before participating, please read our [Community Guidelines](./COMMUNITY_GUIDELINES.md) and [Code of Conduct](./CODE_OF_CONDUCT.md).

## Built With the Cookbook

We showcase **10+ real production projects** built using the Soroban Cookbook in
our [Showcase](./SHOWCASE.md). It includes featured projects, case studies, and a
developer-support section for anyone building on Soroban.

**Built a project with the cookbook?** Open a pull request that adds your project
to `SHOWCASE.md` (name, repo link, one-line description, and which cookbook
patterns you used). This also helps us keep the Phase 8 "#441: 10+ Projects Built"
milestone current.

## Ecosystem Partnerships

We collaborate with other Soroban projects so the patterns documented here are
shaped by the teams actually shipping contracts. The full picture — partner
projects, active collaborations, joint content, cross-promotion, and how to join
— lives in [docs/ecosystem-partnerships.md](./docs/ecosystem-partnerships.md).

For information about our outreach to the Stellar Development Foundation, see [docs/stellar-foundation-contact.md](./docs/stellar-foundation-contact.md).

**Current collaboration tracks:**

| Collaboration | What it produces |
|---|---|
| Streaming payments (SoroStream, StellarStream) | Shared storage trade-off case study for stream state |
| NFT marketplace (soroban-nft-marketplace) | Reviewed [NFT patterns](./docs/nft-patterns.md), [NFT best practices](./docs/nft-best-practices.md), and escrow guidance |
| Explorer and verification (soroban-verify, Soroban Smart Block Explorer) | Corrected [deployment](./book/src/guides/deployment.md) and upgrade guidance |
| Oracle safety (soroban-oracle-safety) | Staleness and sanity-bound guidance in the oracle examples |
| Wallet stack (astroid) | Integration notes in the [wallet integration guide](./docs/wallet-integration.md) |
| Monthly community call | Demos, Q&A, and announcements on the [governance cadence](./GOVERNANCE/) |

**Cross-promotion is reciprocal:** we list a project and describe precisely which
cookbook patterns it uses, and we ask for exactly one thing in return — a line in
your README linking to the page you used. Any project can ask to be removed from
all listings and we will remove it in the next pull request.

**Want to collaborate?** Open an issue describing your project, which cookbook
pages you used, and whether you want a case study, a documentation review, or a
demo slot on the monthly call. See
[How to propose a partnership](./docs/ecosystem-partnerships.md#7-how-to-propose-a-partnership).
For institutions, protocols, and developer tool providers seeking formal collaboration, review our
[Formal Partnership Proposal Framework](./docs/formal-partnership-proposal.md), which details qualification criteria, mutual commitments, and an executable MOU template.

## Featured Projects

We feature the first projects built with the cookbook, each with a case study, a
runnable demo, and an interview. The full page lives in
[docs/featured-projects.md](./docs/featured-projects.md).

| # | Project | Focus |
|---|---|---|
| 1 | [SoroStream](https://github.com/SoroStream/sorostream-contracts) | Storage-type trade-offs under a rent budget |
| 2 | [soroban-nft-marketplace](https://github.com/waveforge-labs/soroban-nft-marketplace) | Escrow authorization in marketplace settlement |
| 3 | [soroban-verify](https://github.com/SorobanVerify/soroban-verify) | Reproducible deployments and contract verification |
| 4 | [Micopay Protocol](https://github.com/Micopay/micopay-protocol) | Balances that survive TTL expiry |
| 5 | [astroid](https://github.com/ASTROIDX556) | One error vocabulary across contract, SDK, API, and UI |

**Promotion is scheduled:** a weekly demo clip, a monthly case study or interview
published on the [monthly call](./GOVERNANCE/), and a re-check of each promoted
link every release. Any project can ask to be removed from all listings.

**Want to be featured?** Build something that ships a Soroban contract, tell us
which cookbook pages you used, and we will write the case study and schedule the
demo slot. See
[How a project gets featured](./docs/featured-projects.md#7-how-a-project-gets-featured).

## Feedback System

We have implemented a comprehensive feedback system to collect and manage input from our community. The system is located in the `docs/feedback-system/` directory.

### How to Provide Feedback

1. **Use the Feedback Form**: Copy the template from `docs/feedback-system/forms/feedback-form-template.md` and fill it out.
2. **Submit via GitHub**: Create an issue or pull request with your feedback.
3. **Participate in Surveys**: Copy and fill out our [Community Survey Template](./docs/feedback-system/surveys/USER_SURVEY_TEMPLATE.md) or join external survey links.

### Community & Feedback Channels

To make providing feedback as easy and integrated as possible, you can access the following channels:
- **Quarterly Surveys**: We run regular user surveys to gather structured feedback on cookbook clarity, missing examples, and environment setup ease. See our [User Surveys Documentation & Process](./docs/feedback-system/surveys/README.md).
- **Google Forms Survey**: Submit quick structured feedback online via our [Google Forms Survey Link](https://forms.google.com/soroban-cookbook-community-survey).
- **GitHub Discussions**: Share ideas and participate in community polls in the [Discussions Forums](https://github.com/gloriaibrahim2002-blip/Soroban-Cookbook-/discussions).
- **Discord Community**: Chat live with maintainers and other Soroban developers in the `#soroban` channel on [Stellar Discord](https://discord.gg/stellardev).

### Review Process

All feedback and contributions go through our review process:
1. Initial acknowledgment within 2 business days
2. Content and quality review
3. Decision and communication
4. Action tracking and implementation

### Action Tracking

We track all feedback-driven actions using:
- GitHub Issues for individual tasks
- Project boards for status visualization
- Regular status updates in our community channels

### Communication

We commit to:
- Acknowledging all feedback within 2 business days
- Providing regular status updates
- Closing the loop on all submitted feedback

For more details, see the [Feedback System Documentation](docs/feedback-system/README.md).

## Monthly Community Call Governance

The Soroban Cookbook runs monthly community calls to share progress, demo examples, and answer questions. All call templates and governance documents are maintained in the [GOVERNANCE/](./GOVERNANCE/) directory (start with the [governance overview](./GOVERNANCE/README.md); it is also published in the book under Community → Governance):

### Infrastructure

- [Infrastructure Setup](./GOVERNANCE/infrastructure-setup.md) — video platform (Jitsi Meet), calendar, registration, and recording configuration
- [Calendar (ICS)](./GOVERNANCE/calendar/soroban-cookbook-community-call.ics) — importable recurring event (first Tuesday, 16:00 UTC)
- [Registration Guide](./GOVERNANCE/registration/README.md) — GitHub Discussions RSVP form and workflow
- [Recording Workflow](./GOVERNANCE/recording/README.md) — recording, captioning, upload, and archival

### Process Templates & Guides

- **Schedule:** First Tuesday of every month at 16:00 UTC. Subscribe to the [monthly community call calendar](https://raw.githubusercontent.com/Soroban-Cookbook/Soroban-Cookbook-/main/GOVERNANCE/monthly-community-call.ics); calendar apps convert the UTC time to your local time and include reminders one week and one day before each call.
- **Join details:** The call platform and join link are announced for each event and added to the calendar when confirmed. Announcements include local-time conversions; schedule changes are announced at least 30 days ahead.
- [Agenda Template](./GOVERNANCE/monthly-call-agenda-template.md)
- [Format Guidelines](./GOVERNANCE/monthly-call-format-guidelines.md)
- [Moderation Guide](./GOVERNANCE/monthly-call-moderation-guide.md)
- [Q&A Process](./GOVERNANCE/monthly-call-qa-process.md)
- [Follow-up Process](./GOVERNANCE/monthly-call-followup-process.md)
- [Community Call Archive](./GOVERNANCE/notes/README.md) — searchable notes, recordings, transcripts, and action items

**To join the next call:** Subscribe to the [calendar](./GOVERNANCE/calendar/soroban-cookbook-community-call.ics) and watch [GitHub Discussions](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/discussions) for the monthly RSVP thread.

To propose a topic, moderate a session, or improve the process, open an issue or pull request in this repository.

## First Workshop

We are planning a hands-on workshop, *Build Your First Soroban Contracts*, for
developers new to Soroban. The plan covers the agenda (built on the basics and
token examples in this repository), registration, delivery, and the follow-up
checklist. The date and platform are announced in the plan once they are set.

- [Workshop Plan](./docs/workshop-plan.md)

To volunteer as a facilitator or helper, or to suggest a topic, open an issue or
a pull request against the plan.

## Project Templates

We provide three complete full-stack starter templates in the [`templates/`](./templates/) directory to help developers build and launch dApps rapidly:

- [Templates Overview & Guide](./templates/README.md)
- [🪙 Fungible Token dApp](./templates/token-dapp/)
- [🎨 NFT Marketplace dApp](./templates/nft-marketplace-dapp/)
- [🏛️ DAO Governance & Treasury dApp](./templates/dao-governance-dapp/)

To contribute a new template or improve an existing one, check out the [Project Templates Guide](./docs/project-templates.md).

## Workshop Materials

We provide a complete, reusable workshop curriculum for teaching Soroban development in [`docs/workshop/`](./docs/workshop/). The materials cover five modules spanning environment setup through advanced patterns and testnet deployment:

| Material | Description |
|---|---|
| [Workshop README](./docs/workshop/README.md) | Overview, agenda, prerequisites, and setup instructions |
| [Slide Decks](./docs/workshop/slides/) | Marp-compatible Markdown slides for all 5 modules |
| [Hands-on Exercises](./docs/workshop/exercises/) | Lab exercises with starter code and solutions, referencing cookbook examples |
| [Facilitator Guide](./docs/workshop/facilitator-guide.md) | Timing, talking points, common pitfalls, and Q&A prep per module |
| [Participant Guide](./docs/workshop/participant-guide.md) | Setup instructions, step-by-step workbook, and reference links |

The workshop is designed for instructor-led delivery (2 days or 4 half-day sessions) but also works for self-paced study. To adapt or contribute improvements, open a pull request modifying files under `docs/workshop/`.

---

## IDE & Tooling Integration

The repo ships a shared VS Code setup in [`.vscode/`](./.vscode/): recommended extensions, rust-analyzer running clippy with CI flags, tasks for tests, smoke tests, coverage, lint, and the book, CodeLLDB debug configs, and Soroban snippets. Setup steps for IntelliJ IDEA and RustRover, the linting tools, and the testing tools are covered in [docs/ide-integration.md](./docs/ide-integration.md).

If you change a CI lint or test command, update the matching task in `.vscode/tasks.json` and the tables in `docs/ide-integration.md` too.

---

## Wallet Support

Besides Freighter, xBull, and Albedo ([Wallet Integration Guide](./docs/wallet-integration.md)), the cookbook has tested adapter examples for **Hana**, **LOBSTR**, and **Ledger**, and shows how to use Stellar Wallets Kit for multi-wallet support. See [docs/additional-wallets.md](./docs/additional-wallets.md) for the examples, comparison guide, and testing checklist. The code is in [`docs/wallet-examples/`](./docs/wallet-examples/), and `npm test` there runs the unit tests.

To add a wallet, implement the `WalletAdapter` interface in `docs/wallet-examples/src/`, add tests to `test/adapters.test.ts`, and add a column to the comparison matrix.

---

## Roadmap Input Process

The Soroban Cookbook has a structured process for community members to propose additions to the project roadmap. See [docs/roadmap-input-process.md](./docs/roadmap-input-process.md) for:

- How to submit roadmap proposals (GitHub Discussions, issues, community calls)
- The review and triage process
- How community votes work
- The quarterly update cadence

---

## 📍 Table of Contents
- [New Here? Start with Onboarding](#-new-here-start-with-onboarding)
- [Featured Projects](#featured-projects)
- [Community Office Hours](#️-community-office-hours)
- [Monthly Community Call Governance](#monthly-community-call-governance)
- [First Workshop](#first-workshop)
- [Ecosystem Partnerships](#ecosystem-partnerships)
- [Project Templates](#project-templates)
- [Workshop Materials](#workshop-materials)
- [Ways to Contribute](#-ways-to-contribute)
- [Development Environment Setup](#️-development-environment-setup)
- [Local Development](#️-local-development)
- [Code Style Guidelines](#-code-style-guidelines)
- [Project Structure](#️-project-structure)
- [Pull Request Process](#-pull-request-process)
- [Testing Requirements](#-testing-requirements)
- [Changelog Entries](#changelog-entries)
- [Example Contribution Template](#-example-contribution-template)
- [Validation Steps](#-validation-steps)
- [Recognition System](#-recognition-system)
- [Community Metrics](#-community-metrics)

## 👋 New Here? Start with Onboarding

If this is your first time in the Soroban Cookbook community, head to **[docs/onboarding.md](./docs/onboarding.md)** before reading the rest of this file.

The onboarding guide covers:

- Learning paths tailored to your background (new to Stellar, Rust dev, EVM dev, or ready to contribute)
- A first-steps checklist to get your environment running and your first PR open
- Community channels and how to ask for help effectively
- External resources — official docs, tools, and learning materials
- Answers to common first-timer questions

Once you have worked through the onboarding guide and run `cargo test --workspace` successfully, come back here for the full contribution process.

---

## 🏆 Recognition System

Your name is added to the "Everyone Who Has Contributed" list in
[CONTRIBUTORS.md](./CONTRIBUTORS.md) and to the book's
[Contributors](./book/src/contributors.md) page when maintainers regenerate
them. Both lists are built from Git history with
`scripts/generate-contributors.sh`, so commit with an
email linked to your GitHub account (or your GitHub noreply address) to get a
profile link. To regenerate locally:

```bash
./scripts/generate-contributors.sh CONTRIBUTORS.md   # updates only the marked section
./scripts/generate-contributors.sh                   # rewrites book/src/contributors.md
```

Tiers and awards are covered in the [recognition system](./docs/recognition-system.md).

## 📊 Community Metrics

The Soroban Cookbook tracks community health transparently so contributors can see
the impact of their work and maintainers can identify friction early.

| Resource | Description |
|---|---|
| [Community Metrics](./docs/community-metrics.md) | Full metric definitions, targets, and alert thresholds |
| [Community Dashboard](./docs/community-dashboard.md) | Rolling weekly data table + monthly narrative reports |
| [Documentation Metrics](./docs/documentation-metrics.md) | Page views, search queries, popular content, user paths |

### What We Track

- **Growth** — new contributors, stars, forks, unique clone traffic
- **Engagement** — issue response time, PR review velocity, discussion activity
- **Content Quality** — CI pass rate, test coverage, Clippy warnings
- **Community Health** — bus factor, contributor retention, CoC incidents
- **Documentation** — page views, search queries, popular content, user paths, feedback submissions, satisfaction scores

### Documentation Analytics

The project uses privacy-respecting analytics to understand how developers
use the documentation:

- **mdBook** — `book/analytics.js` tracks page views, search queries, and user paths
- **Webapp** — `webapp/src/lib/analytics.ts` tracks page views and search queries

Both scripts are cookie-free, PII-free, respect Do-Not-Track, and use
`navigator.sendBeacon` for non-blocking data transmission. See the
[privacy section](./docs/documentation-metrics.md#privacy--data-handling) of
the documentation metrics dashboard for full details.

### How You Contribute to the Numbers

Every merged PR, answered issue, and submitted feedback form flows into these metrics
and feeds the [Recognition System](./docs/recognition-system.md). You can:

- Participate in quarterly satisfaction surveys (announced in GitHub Discussions).
- Flag data anomalies by opening an issue tagged `metrics-anomaly`.
- Propose new metrics in a GitHub Discussion under the `Ideas` category.

---

## 🎯 Ways to Contribute

## 📋 Submission Guidelines

All contributions must follow these guidelines:

1. **Test Coverage**: Every change touching contract logic requires test coverage (see [Testing Requirements](#-testing-requirements))
2. **Code Style**: Run `cargo fmt --all -- --check` and `cargo clippy --tests --lib -- -D warnings` locally before opening a PR
3. **Documentation**: Update relevant documentation when adding or modifying examples
4. **Commits**: Use conventional commit messages (e.g., `feat:`, `fix:`, `docs:`)
5. **PR Process**: Link related issues using `Closes #<issue-number>` in the PR description
6. **Lock Files (`Cargo.lock`)**: Lock files are always committed in this repository (root workspace and template sub-workspaces). This ensures reproducible builds for runnable example and application crates, consistent CI behavior, and reliable vulnerability auditing via `cargo-audit`. Never remove or add `Cargo.lock` to `.gitignore`.
7. **Paired Examples**: Some examples implement overlapping patterns (for example, `advanced/02-beacon-proxy` and `advanced/23-beacon-proxy-factory`). When you fix a bug or change behavior in one, check the other and update both, and keep their cross-reference doc comments accurate. The two examples are intentionally distinct, so note any remaining difference in your PR description.
8. **Changelog**: Every pull request that changes contract code adds an entry to [`CHANGELOG.md`](./CHANGELOG.md) under `[Unreleased]` — see [Changelog Entries](#changelog-entries) below. CI enforces this; `[skip changelog]` in the PR title is reserved for changes that cannot affect learners.

### 🗓️ Community Office Hours

We run **regular office hours** so you can bring questions, get unblocked, and
talk through contract design with maintainers and other contributors. Office
hours complement the [monthly community call](#monthly-community-call-governance):
the call is for demos and announcements, office hours are for open Q&A.

**Schedule**

- **Weekly**, every **Thursday at 16:00 UTC** (60 minutes).
- No session on the week of the monthly community call — join the call instead.
- The next session date is always posted in the [README](./README.md#community-office-hours)
  and in GitHub Discussions under the `Office Hours` category.

**Platform**

- Hosted on **Discord** in the `#soroban` channel on
  [Stellar Discord](https://discord.gg/stellardev), with a fallback video room
  link posted in the Discussion thread before each session.
- No registration required; drop in for any part of the hour.

**Promotion**

- Announced in GitHub Discussions and the `#soroban` Discord channel at least
  48 hours ahead, with the agenda and any pre-submitted questions.
- Included in the monthly call recap and the [Community Dashboard](./docs/community-dashboard.md).

**Q&A format**

1. **Pre-submitted questions** — post in the Discussion thread or comment on the
   tracking issue; these are answered first.
2. **Live questions** — raise your hand in the channel; the moderator queues them.
3. **Deep dives** — anything needing more than ~5 minutes is moved to a follow-up
   issue or a dedicated pairing session.

See the [Q&A Process](./GOVERNANCE/monthly-call-qa-process.md) for the moderation
conventions we reuse.

**Recording and notes**

- Sessions are **not recorded by default** to keep the space open for candid
  questions; if a session is recorded, everyone is told at the start.
- Written notes, answered questions, and links are published after each session
  in the `Office Hours` Discussion category and summarized in the
  [Community Dashboard](./docs/community-dashboard.md).
- Action items become GitHub issues tagged `office-hours`.

**Want to host or propose a topic?** Open an issue describing the topic and
which cookbook pages it relates to, or volunteer as moderator in the Discussion
thread.

---

## Changelog Entries

The changelog at [`CHANGELOG.md`](./CHANGELOG.md) is the record learners consult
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

## 🛠️ Local Development

A root `Makefile` wraps the same commands CI runs, so you don't need to know
about `scripts/ci-workspace.sh` (it skips the crates listed in
`scripts/ci-exclude-packages.txt`, exactly like CI):

```bash
make help    # list targets
make test    # workspace tests
make lint    # cargo fmt --check + clippy -D warnings
make build   # release build for wasm32v1-none (adds the target if missing)
make book    # build the mdBook into book/book-output (needs: cargo install mdbook --locked)
make clean   # cargo clean + remove book/book-output
```

Run `make lint test` before opening a PR. To work on a single example, `cd`
into it and use `cargo test` as shown below.

### Lock File Policy (`Cargo.lock`)

This repository contains both library-style contract examples and application-style runnable crates/templates (e.g. starter dApps in `templates/`). To guarantee:
1. **Reproducible builds**: `cargo build` and `cargo install` produce deterministic binaries across local environments and CI on any date.
2. **Reliable security audits**: `cargo-audit` accurately checks all committed transitive dependencies against the advisory database.
3. **CI cache stability**: Workflow cache keys are tied to `hashFiles('**/Cargo.lock')`.

**Policy rules:**
- `Cargo.lock` files are **always committed** for the root workspace and standalone template workspaces (`templates/dao-governance-dapp`, `templates/token-dapp`).
- When adding or upgrading dependencies, always include the updated `Cargo.lock` in your pull request.
- `Cargo.lock` must never be added to `.gitignore`.

## 🧪 Testing Requirements

Every change that touches contract logic needs test coverage before it merges. This section covers the commands you need day-to-day; for testing patterns, fixtures, and best practices, see the [Testing Guide](./book/src/guides/testing.md) and [Testing Best Practices](./book/src/docs/testing-best-practices.md).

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

The repository's [pre-commit hooks](./doc/pre-commit.md) run formatting and typo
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
