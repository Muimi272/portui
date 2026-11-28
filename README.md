# portui

A fast, keyboard-driven terminal UI for inspecting and managing **TCP / UDP ports** — see which process owns a port, how long it has been running, and kill it without leaving the terminal.

_English · [简体中文](README-zh.md)_

Built in Rust with [ratatui](https://github.com/ratatui/ratatui) + [crossterm](https://github.com/crossterm-rs/crossterm).

```
┌ Port Monitor 1-14/37 ────────────────────────────────── auto-refresh 1s ┐
│PORT   PID    STATUS       NAME          STARTED (UTC)        RUNTIME    │
│3000   12844  LISTEN       node.exe      2025-11-28 09:12:03  02h 41m 12s│
│5173   9032   LISTEN       node.exe      2025-11-28 11:04:55  00m 49s    │
│5432   4410   LISTEN       postgres.exe  2025-11-27 22:31:10  13h 22m 55s│
│8080   7712   ESTABLISHED  java.exe      2025-11-28 08:00:41  03h 53m 26s│
│5353   2104   UDP          svchost.exe   2025-11-26 19:45:02  1d 04h 09m │
│                                                                         │
│ ↑/↓ scroll · : command · q quit                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

## Features

- **One row per socket owner** — port, PID, status, process name, start time (UTC), runtime, executable path and full command line.
- **Live auto-refresh** every second, no manual reload.
- **Dual-stack aware** — IPv4 and IPv6 entries for the same port/PID/status are collapsed into a single row.
- **Fuzzy filter** — `f chrome` matches `Google Chrome`, `chrome.exe`, a command line, a PID or a port; `gb` even matches `git bash`.
- **Jump to a port** — `g 8080` scrolls the list to that port and reports how many sockets matched.
- **Kill processes** — by PID (`k 12844`) or by every process bound to a port (`k -p 3000`), using process-tree termination so child processes are not left behind.
- **Vim-style command palette** — press `:`, type, `Enter`; the status bar always shows the available commands.
- **CJK-aware layout** — full-width characters are measured correctly when positioning the popup cursor.
- **Safe terminal handling** — alternate screen and raw mode are restored on exit, and the UI never scrolls your shell away.

## Platform support

Socket enumeration is provided by [`netstat2`](https://crates.io/crates/netstat2), and process termination by [`kill_tree`](https://crates.io/crates/kill_tree).

| Platform | Status                     |
| -------- | -------------------------- |
| Windows  | Supported (primary target) |
| Linux    | Supported                  |
| macOS    | Supported                  |

> The project uses Rust **edition 2024**, so a recent stable toolchain (1.85+) is required.

## Installation

### Prebuilt binaries

Pushing a `v*` tag triggers GitHub Actions to build and publish archives for Linux (x86_64), macOS (Apple Silicon) and Windows (x86_64) on the **Releases** page. Download the archive for your platform, extract it and run `portui`.

### From source

```bash
git clone https://github.com/Muimi272/portui.git
cd portui
cargo build --release
```

The binary is written to `target/release/portui` (`portui.exe` on Windows).

### Run directly with Cargo

```bash
cargo run --release
```

## Usage

Launch the app in any terminal:

```bash
portui
```

Press `:` to open the command palette. Everything is keyboard driven:

| Key                   | Action                       |
| --------------------- | ---------------------------- |
| `↑` / `↓`             | Move selection one row       |
| `PageUp` / `PageDown` | Move one screen up / down    |
| `Home` / `End`        | Jump to the first / last row |
| `:`                   | Open the command palette     |
| `q`                   | Quit                         |
| `Ctrl+C`              | Quit from anywhere           |

### Commands

| Command             | Description                                                              |
| ------------------- | ------------------------------------------------------------------------ |
| `q`, `quit`, `exit` | Quit the application                                                     |
| `k <PID>`           | Kill the process with the given PID (and its children)                   |
| `k -p <PORT>`       | Kill every process listening on / bound to `<PORT>`                      |
| `f <keyword>`       | Fuzzy-filter rows by port, PID, status, name, executable or command line |
| `f`                 | Clear the current filter                                                 |
| `g <PORT>`          | Scroll the list to the first row using `<PORT>`                          |

Inside the palette: `Enter` runs the command, `Esc` cancels it.

### Example session

1. `:f node` — narrow the list to Node.js processes.
2. `:g 5173` — jump straight to the Vite dev server.
3. `:k -p 5173` — free the port, then press `q` to leave.

## How it works

```
src/
├── main.rs        # Entry point: builds App and runs it
├── lib.rs         # Library root, re-exports app / model / util
├── app/
│   ├── mod.rs     # TUI: event loop, key handling, table rendering, filtering
│   └── tests.rs   # Unit tests: filtering, scrolling, commands, render snapshots
├── model/
│   └── mod.rs     # Socket scanning (netstat2 + sysinfo) and process killing
└── util/
    └── mod.rs     # Duration formatting helper
```

1. `Monitor::scan` enumerates sockets with `netstat2` for both IPv4/IPv6 and TCP/UDP.
2. Each socket's associated PIDs are resolved to process details with `sysinfo` (name, start time, runtime, executable, command line).
3. `App` refreshes that snapshot once per second, applies the active filter, sorts rows by port → PID → status, and renders the visible window with `ratatui`.
4. Killing uses `kill_tree`, so the whole process tree is terminated rather than a single PID.

## Development

```bash
cargo test          # Unit + render snapshot tests
cargo fmt           # Format
cargo clippy        # Lints
```

The test suite covers fuzzy matching, wide-character widths, epoch → UTC conversion, filter/scroll bounds, command parsing errors, and snapshot rendering of the table and command popup.

## License

Released under the [MIT License](LICENSE). Copyright (c) 2026 Muimi272.
