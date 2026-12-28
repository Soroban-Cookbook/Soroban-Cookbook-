# Adding an Example or Template

## Project Templates

We provide three complete full-stack starter templates in the [`templates/`](../../templates/) directory to help developers build and launch dApps rapidly:

- [Templates Overview & Guide](../../templates/README.md)
- [🪙 Fungible Token dApp](../../templates/token-dapp/)
- [🎨 NFT Marketplace dApp](../../templates/nft-marketplace-dapp/)
- [🏛️ DAO Governance & Treasury dApp](../../templates/dao-governance-dapp/)

To contribute a new template or improve an existing one, check out the [Project Templates Guide](../project-templates.md).



## Workshop Materials

We provide a complete, reusable workshop curriculum for teaching Soroban development in [`docs/workshop/`](../workshop/). The materials cover five modules spanning environment setup through advanced patterns and testnet deployment:

| Material | Description |
|---|---|
| [Workshop README](../workshop/README.md) | Overview, agenda, prerequisites, and setup instructions |
| [Slide Decks](../workshop/slides/) | Marp-compatible Markdown slides for all 5 modules |
| [Hands-on Exercises](../workshop/exercises/) | Lab exercises with starter code and solutions, referencing cookbook examples |
| [Facilitator Guide](../workshop/facilitator-guide.md) | Timing, talking points, common pitfalls, and Q&A prep per module |
| [Participant Guide](../workshop/participant-guide.md) | Setup instructions, step-by-step workbook, and reference links |

The workshop is designed for instructor-led delivery (2 days or 4 half-day sessions) but also works for self-paced study. To adapt or contribute improvements, open a pull request modifying files under `docs/workshop/`.

---



## Wallet Support

Besides Freighter, xBull, and Albedo ([Wallet Integration Guide](../wallet-integration.md)), the cookbook has tested adapter examples for **Hana**, **LOBSTR**, and **Ledger**, and shows how to use Stellar Wallets Kit for multi-wallet support. See [docs/additional-wallets.md](../additional-wallets.md) for the examples, comparison guide, and testing checklist. The code is in [`docs/wallet-examples/`](../wallet-examples/), and `npm test` there runs the unit tests.

To add a wallet, implement the `WalletAdapter` interface in `docs/wallet-examples/src/`, add tests to `test/adapters.test.ts`, and add a column to the comparison matrix.

---
