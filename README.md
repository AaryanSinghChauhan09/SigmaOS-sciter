# SigmaOS-sciter

Sciter embeddable HTML/CSS/JS UI engine for SigmaOS

## Overview
- **Category**: `platform`
- **Repository**: [AaryanSinghChauhan09/SigmaOS-sciter](https://github.com/AaryanSinghChauhan09/SigmaOS-sciter)
- **License**: GPL-3.0-or-later
- **Release Model**: Rolling release (`0.1.0`, no release tags)

## Architecture & Principles
- `#![forbid(unsafe_code)]` enforced
- Structured error handling via `thiserror`
- Deterministic Arrange-Act-Assert unit tests
- Environment-variable configuration only (no hardcoded credentials)

## Commands

```sh
sigmaos-sciter info                        runtime/binding detection
sigmaos-sciter env                         environment exports
sigmaos-sciter run <script.py> [args...]   run a script with the runtime
sigmaos-sciter check <module>              check a Python module import
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
