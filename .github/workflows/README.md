# GitHub Actions Workflows

This directory contains GitHub Actions workflows that automate CI, CD, and community
operations for the Soroban Cookbook.

## Workflow Inventory

| Workflow | File | Trigger | Purpose |
|---|---|---|---|
| Malware scan | `malware-scan.yml` | `push`, `pull_request` | Scans for hidden supply-chain payloads (required check) |
| Test & Lint | `test.yml` | `push`, `pull_request` | Rust fmt, Clippy, tests, snapshot tests, WASM build, doc tests |
| Security Audit | `security-audit.yml` | `push`, `pull_request`, weekly | `cargo audit` for known vulnerabilities in dependencies |
| Docs Quality | `docs-quality.yml` | `push`/`pull_request` on docs paths | Internal link check and mdBook build |
| Deploy Docs | `deploy-docs.yml` | Push to `main` | Validate, then publish the mdBook to GitHub Pages |
| Templates | `templates.yml` | `push`/`pull_request` on `templates/` | Build and test the starter templates |

## Docs Quality Workflow

`docs-quality.yml` keeps links in the book from rotting:

- **Internal links** are checked by `scripts/check_book_links.py`. Any relative
  link to a missing file, or a `SUMMARY.md` entry pointing at a missing
  chapter, fails the job. Run it locally before pushing:

  ```bash
  python3 scripts/check_book_links.py --baseline book/linkcheck-baseline.txt
  ```

  `book/linkcheck-baseline.txt` lists older broken links that are still being
  cleaned up. They show as warnings. Remove entries as you fix them; do not add
  new ones.
- **Book build** runs `mdbook build` on the pull request.
