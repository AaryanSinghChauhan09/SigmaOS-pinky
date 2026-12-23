# SigmaOS-pinky

`pinky(1)`-compatible lightweight finger — prints user information from
the utmp database in short (default) or long format.

- **Category:** Base / POSIX tools
- **Language:** Rust

## CLI

```
pinky [OPTION]... [USER]...

  -l    produce long format output for the specified USERs
  -b    omit the user's home directory and shell in long format
  -h    omit the user's project file in long format
  -p    omit the user's plan file in long format
  -s    do short format output, this is the default
  -f    omit the line of column headings in short format
  -w    omit the user's full name in short format
  -i    omit the user's full name and remote host in short format
  -q    omit the user's full name, remote host and idle time
        in short format
      --help        display this help and exit
      --version     output version information and exit
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-finger](https://github.com/AaryanSinghChauhan09/SigmaOS-finger) — full finger client
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
