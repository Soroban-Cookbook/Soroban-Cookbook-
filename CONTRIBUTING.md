# Contributing to Soroban-Cookbook

Welcome! Before participating, please read our [Community Guidelines](./COMMUNITY_GUIDELINES.md), [Code of Conduct](./CODE_OF_CONDUCT.md), and the [Onboarding Guide](./docs/onboarding.md).

## Quick Start

1. Fork and clone the repository.
2. Run the workspace lint and test checks before making changes:

```bash
make lint test
```

See [Local Development & Code Style](./docs/contributing/code-style.md) for `Makefile` targets, `Cargo.lock` policy, and IDE setup.

## Pick an Issue

- Check open issues (look for `good first issue` or `help wanted`) or propose a change in [GitHub Discussions](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/discussions).
- If you are adding a new contract example or template, see [Adding an Example](./docs/contributing/adding-an-example.md).

## Open a Pull Request

1. Create a focused branch and use conventional commit messages (`feat:`, `fix:`, `docs:`).
2. Add tests for any contract logic changes — see [Testing Requirements](./docs/contributing/testing.md).
3. Add a `CHANGELOG.md` entry under `[Unreleased]` when changing contract code — see [Pull Request Process](./docs/contributing/pull-requests.md).
4. Run `make lint test` and link the issue (`Closes #<number>`) in the PR description.

## Detailed Guides

- [Code Style & Local Development](./docs/contributing/code-style.md)
- [Testing Requirements & Mutation Testing](./docs/contributing/testing.md)
- [Adding an Example, Template, or Wallet Adapter](./docs/contributing/adding-an-example.md)
- [Pull Request Process & Changelog Entries](./docs/contributing/pull-requests.md)
- [Community, Governance, Office Hours & Recognition](./docs/contributing/community.md)

## Where to Ask Questions

- **Discord:** `#soroban` channel on [Stellar Discord](https://discord.gg/stellardev)
- **Office Hours:** Weekly on Thursdays at 16:00 UTC (see [Community Guide](./docs/contributing/community.md))
- **Discussions:** [GitHub Discussions](https://github.com/Soroban-Cookbook/Soroban-Cookbook-/discussions)
