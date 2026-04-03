# logos-logoscore-tui

A Rust terminal UI (TUI) for managing a running [logoscore](https://github.com/logos-co/logos-logoscore-cli) daemon. Built with [ratatui](https://ratatui.rs) and [crossterm](https://github.com/crossterm-rs/crossterm).

`logoscore-tui` communicates with the logoscore daemon by invoking the `logoscore` CLI as a subprocess with JSON output. No Qt or C++ dependencies are needed.

## Features

- **Dashboard** — Daemon status, uptime, loaded/total module counts, resource summary
- **Modules** — Browse all known modules, view status/CPU/memory, load/unload/reload, inspect methods and dependencies
- **Call** — Interactively call module methods with arguments and view results
- **Events** — Live-stream events from modules in real-time

## Prerequisites

A running logoscore daemon:

```bash
logoscore -D -m ./modules
```

## Building

```bash
# With Nix (recommended) — bundles logoscore binary
nix build

# With cargo (requires logoscore in PATH or LOGOSCORE_BIN set)
cargo build --release
```

## Running

```bash
# From Nix build (logoscore bundled automatically)
./result/bin/logoscore-tui

# With cargo
LOGOSCORE_BIN=/path/to/logoscore cargo run

# Or if logoscore is already in PATH
cargo run
```

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `1-4` | Switch view (Dashboard, Modules, Call, Events) |
| `Tab` / `Shift-Tab` | Cycle views |
| `j/k` or arrows | Navigate lists |
| `Enter` | Select / expand / execute |
| `l` | Load selected module |
| `u` | Unload selected module |
| `r` | Reload selected module |
| `:` | Command input mode |
| `?` | Help overlay |
| `q` / `Esc` | Quit / close overlay |

## Testing

```bash
cargo test
nix flake check  # runs cargo test in Nix sandbox
```
