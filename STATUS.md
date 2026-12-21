# SigmaOS-list-unreleased — Current Working & Connection Status

## Component

- **Name:** SigmaOS-list-unreleased
- **Description:** list-unreleased-compatible scanner for debian/changelog UNRELEASED entries (devscripts)
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
- Differential verification: 21/21 cases byte-identical (stdout+stderr+exit status) to the reference devscripts `list-unreleased`, covering recursion, `-c`/`-R`, missing paths, whitespace-mangled paths, trailing slashes, `./` prefixes, symlinked dirs, and empty-result blank lines.

## Connections

- Contract `provides`: `list-unreleased`, `sigmaos-list-unreleased`.
- Sibling components: `SigmaOS-annotate-output`, `SigmaOS-debc`, `SigmaOS-debdiff`, `SigmaOS-debsums`.
- Interconnect helper: `tools-sigmaos.sh` (`info|test|build|sync|deps|peers|link|status|check`).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none
- **Test evidence:** cargo test
- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
