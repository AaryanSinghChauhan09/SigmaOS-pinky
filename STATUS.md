# SigmaOS-pinky — Current Working & Connection Status

## Component

- **Name:** SigmaOS-pinky
- **Description:** pinky(1)-compatible logged-in users reporter
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: 13 AAA-pattern integration tests under `tests/` covering GECOS fullname expansion, idle-string thresholds, tty stat, padding/truncation helpers, and CLI paths.
- Differential verification: byte-identical stdout/stderr/exit status vs GNU coreutils `pinky` 9.4 across all options (`-a -b -d -H -l -p -q -r -s -t -T -u`, `--lookup`, `-m`/`am i`) on `/var/run/utmp` and `/var/log/wtmp`, plus help/version/error paths.
- Faithful port of coreutils `pinky.c`: glibc `struct utmp` USER_PROCESS scanning via readutmp semantics, GECOS `&`-substitution fullname, tty atime idle/mesg stat (first-space device split, absolute-path handling), `~/.project`/`~/.plan` readers, and locale-dependent time formats.

## Contract

- Provides:  pinky, sigmaos-pinky
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).
