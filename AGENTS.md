# AGENTS.md — SigmaOS-list-unreleased

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#!*` forbid not needed; no unsafe blocks).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.
- Fidelity target: byte-identical observable behaviour vs the reference
  tool where applicable.

## Component notes

- `list-unreleased`-compatible scanner: finds directories containing
  `debian/changelog` whose first line mentions UNRELEASED, lists them
  (or prints entries with `-c`), `-R` disables recursion.
- Replicates reference quirks: `find`-style `‘path’` error messages,
  IFS word-splitting of paths containing whitespace, VCS-dir exclusion
  via full-path regex semantics, blank line for empty result sets, and
  multi-UNRELEASED changelog error path.

## Repository Skill

- Read `.agents/skills/sigmaos-list-unreleased-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.

## Debian / Mint Track (Stability & Packaging)

- [ ] Signed .deb publish into trixie-sigmaos via SigmaOS-pkgs-deb/scripts/publish-deb.sh
- [ ] Installed-system verification on clean trixie: apt install sigmaos-list-unreleased
- [ ] Output byte-identical to Debian reference implementation on trixie

Maintenance & R&D (Debian-like stability):

- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI; record results in wiki/Regression-matrix.md.
