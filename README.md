# SigmaOS-list-unreleased

list-unreleased-compatible scanner — finds packages with pending
(UNRELEASED) changelog entries under a directory tree.

- **Category:** system / packaging tooling
- **Language:** Rust
- **Provides:** `list-unreleased`

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## Behaviour

```
list-unreleased [-c] [-R] [PATH...]
```

- Default: print sorted paths of dirs whose `debian/changelog` first
  line contains UNRELEASED.
- `-c`: print the pending changelog entries instead (with
  `====================` separators and a multi-UNRELEASED warning).
- `-R`: do not recurse (top-level dirs only).

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```
