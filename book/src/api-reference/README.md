# API Reference

This section is the lookup material for building and reviewing Soroban contracts. It starts with the JSON-RPC methods used to talk to the network and a map of the `soroban-sdk` types and macros pinned by this workspace, then collects reference guides, checklists, and security notes for day-to-day work. Use the overview pages when you need a specific method signature or SDK entry point, and the guides when you are planning, testing, or reviewing a contract. Every link points to a page in this book so you can read the material alongside the examples.

## Pages in this section

- [RPC Methods](./rpc-methods.md) — JSON-RPC methods, network endpoints, and request and response shapes for Soroban RPC.
- [Soroban SDK Reference](./soroban-sdk.md) — Map of commonly used `soroban-sdk` 30.x types, macros, authorization, storage, events, and testing helpers.
- [Code Examples](../docs/code-examples.md) — Topic-by-topic index of tested snippets with their crate locations and test commands.
- [Quick Reference](../docs/quick-reference.md) — Command cheat sheet and short snippets for common contract tasks.
- [Best Practices](../docs/best-practices.md) — Guidance on security, efficiency, and maintainability for production contracts.
- [Code Review Checklist](../docs/review-checklist.md) — Pass, fail, or not-applicable checklist for correctness, security, and review quality.
- [Testing Best Practices](../docs/testing-best-practices.md) — Strategy for isolated tests, auth mocking, failure cases, and edge-case coverage.
- [Testing Pitfalls](../docs/testing-pitfalls.md) — Common testing mistakes such as thin coverage, skipped edge cases, and flaky tests, with fixes.
- [Documentation Platform Evaluation](../docs/documentation-platform-evaluation.md) — Comparison of mdBook and Docusaurus for this repository.
- [DeFi Best Practices](../docs/defi-best-practices.md) — Economic, oracle, liquidation, and testing guidance for DeFi protocols.
- [DeFi Security Checklist](../docs/defi-security-checklist.md) — Audit checklist for economic safety, oracle security, liquidations, flash loans, and testing.
- [Security Pitfalls](../docs/security-pitfalls.md) — Soroban-specific security traps around authorization, storage TTLs, and atomic reverts.
- [Storage Pitfalls](../docs/storage-pitfalls.md) — Choosing among temporary, persistent, and instance storage and managing keys and TTLs.
- [Ecosystem Partnerships](../docs/ecosystem-partnerships.md) — Collaboration model, partner projects, and how to propose a partnership.
- [Featured Projects](../docs/featured-projects.md) — Case studies, demos, and interviews for projects built with this cookbook.
- [Common Pitfalls](../docs/common-pitfalls.md) — Beginner API and Rust mistakes plus intermediate storage, auth, and design flaws.
- [Style Guide](../docs/style-guide.md) — Tone, structure, and formatting rules for contributing documentation.
- [Performance Benchmarks](../docs/benchmarks.md) — Benchmark results, fee context, and resource costs for the basic examples.
- [Glossary](../docs/glossary.md) — Definitions of Soroban and Stellar terms used throughout the book.
- [Translation Infrastructure](../docs/translation-infrastructure.md) — Crowdin-based translation process and the platform rationale.
- [Translation Workflow](../docs/translation-workflow.md) — End-to-end workflow for keeping translations in sync with the English source.
- [Common Patterns](../docs/common-patterns.md) — Reusable contract building blocks linked to runnable examples.
- [Factory, Proxy, and Registry Patterns](../docs/cross-contract-patterns.md) — Cross-contract architecture patterns and their failure modes.
- [Token Development Walkthrough](../docs/token-development-video.md) — Outline and resources for token design, testing, and deployment.
- [DeFi Development Walkthrough](../docs/defi-development-video.md) — Outline for building, securing, and testing a constant-product AMM.
- [Wallet Ecosystem Survey](../docs/wallet-ecosystem.md) — Survey of Soroban-compatible wallets and an integration priority list.
- [Wallet Integration Guide](../docs/wallet-integration.md) — Practical frontend integration patterns and user flows for common wallets.
- [Security Best Practices](../docs/security-best-practices.md) — Vulnerabilities, defensive patterns, and a pre-deployment audit checklist.
- [Site Search](../docs/search.md) — How to use the book's built-in full-text search.
- [Architecture Guide](../docs/architecture-guide.md) — Pattern selection, storage strategy, access control, and scalability trade-offs.
- [Advanced Patterns Guide](../docs/advanced-patterns.md) — Architecture decisions and trade-offs for advanced cookbook patterns.
- [Audit Report](../docs/audit_report.md) — External audit results for the DeFi, NFT, governance, and token examples.
