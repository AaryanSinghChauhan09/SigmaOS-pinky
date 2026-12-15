# SigmaOS-pinky

`SigmaOS-pinky` is a byte-faithful Rust port of the `pinky(1)` command: a
lightweight `finger`-style reporter that prints logged-in users from the
utmp accounting file, in short (default) or long (`-l`) format.

## What it does

`pinky [OPTION]... [USER]...` prints one line per `USER_PROCESS` utmp
record, or a verbose finger-style entry per named user with `-l`.

Supported surface:

- **utmp parsing** — glibc `struct utmp` 384-byte records via the same
  `read_utmp` semantics as SigmaOS-who (`READ_UTMP_USER_PROCESS` filter
  and Linux boot-time fixups).
- **Short format** — `Login Name TTY Idle When Where` columns with
  configurable omissions: `-f` (no heading), `-w` (no full name),
  `-i` (no name/host), `-q` (no name/host/idle).
- **Long format (`-l`)** — `Login name`/`In real life`/`Directory`/
  `Shell` plus `~/.project` and `~/.plan` contents; `-b`/`-h`/`-p`
  suppress the home/shell, project, and plan sections.
- **GECOS expansion** — full name taken up to the first `,`, with `&`
  replaced by the capitalized login name (`create_fullname`).
- **Idle time** — from the tty's atime: blank under 60s, `HH:MM` under a
  day, `Nd` days otherwise, `?????` when unknown.
- **Mesg state** — ` `/`*`/`?` from `S_IWGRP` on `/dev/<line>` (first
  space splits the device name; absolute paths stat'ed directly).
- **Time formats** — `%Y-%m-%d %H:%M` in hard locales, `%b %e %H:%M`
  otherwise, via libc `strftime`/`localtime`.
- **Host display** — `ut_host` printed verbatim with `:`-split X display
  suffix; hostname canonicalization via `getaddrinfo(AI_CANONNAME)`.
- **Options** — `sfwiqbhlp` plus `--help`/`--version`; getopt_long with
  unique-prefix abbreviation and permutation.

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## See Also

- [SigmaOS-who](https://github.com/AaryanSinghChauhan09/SigmaOS-who) —
  sibling utmp login reporter sharing the record-parsing machinery
- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet
  connector and registry
