# Code Style and Tooling

## IDE & Tooling Integration

The repo ships a shared VS Code setup in [`.vscode/`](../../.vscode/): recommended extensions, rust-analyzer running clippy with CI flags, tasks for tests, smoke tests, coverage, lint, and the book, CodeLLDB debug configs, and Soroban snippets. Setup steps for IntelliJ IDEA and RustRover, the linting tools, and the testing tools are covered in [docs/ide-integration.md](../ide-integration.md).

If you change a CI lint or test command, update the matching task in `.vscode/tasks.json` and the tables in `docs/ide-integration.md` too.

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
