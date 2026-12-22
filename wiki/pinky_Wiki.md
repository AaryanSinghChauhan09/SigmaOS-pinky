# SigmaOS-pinky Component Wiki

pinky(1)-compatible lightweight finger user information reporter

## Overview

SigmaOS-pinky is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** beta

**Provides:** `pinky`, `sigmaos-pinky`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** cargo test; byte-identical stdout/stderr/exit status vs GNU coreutils pinky 9.4 across the full option surface (sfwiqbhlp, --help/--version, operand filtering) and C/C.UTF-8/en_US.UTF-8/POSIX locales

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Maintained

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
