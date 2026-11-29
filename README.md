<div align="center">

# Portui

**A fast, keyboard-driven terminal UI for inspecting local TCP/UDP sockets and managing the processes behind them.**

Stop juggling `netstat`, `lsof`, and `taskkill` — see every open port, who owns it, and kill it without leaving the keyboard.

[![Release](https://img.shields.io/github/v/release/Muimi272/portui?style=flat-square&color=blue)](https://github.com/Muimi272/portui/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/Muimi272/portui/release.yml?style=flat-square)](https://github.com/Muimi272/portui/actions)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-lightgrey?style=flat-square)](https://github.com/Muimi272/portui/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-green?style=flat-square)](LICENSE)

_English · [简体中文](README-zh.md)_

</div>

## ✨ Highlights

- **Live socket inspection** — Refreshes every second with local ports, PIDs, TCP/UDP state, process name, UTC start time, uptime, executable path, and full command line.
- **Vim-style command prompt** — Press `:` to fuzzy-filter (`f`), jump to a port (`g`), or kill processes (`k`) without ever leaving the keyboard.
- **Process-tree aware killing** — Terminate a single PID or every process bound to a port, including child processes.
- **Cross-platform** — Native on Windows, Linux, and macOS, built with [ratatui](https://github.com/ratatui/ratatui) and [crossterm](https://github.com/crossterm-rs/crossterm).

## 🚀 Quick Start

```bash
# 1. Grab a prebuilt binary from the Releases page, or build from source:
cargo install --git https://github.com/Muimi272/portui.git --locked

# 2. Launch it
portui
```

> Inspecting or killing sockets owned by the system may require elevated permissions (`sudo` on Linux/macOS, Administrator on Windows).

## 📦 Installation

### Pre-built binaries (recommended)

Download the binary for your platform from the [latest release](https://github.com/Muimi272/portui/releases):

| Platform              | Asset                                 |
| --------------------- | ------------------------------------- |
| Linux (x86_64)        | `portui-<version>-linux-x86_64`       |
| macOS (Apple Silicon) | `portui-<version>-macos-aarch64`      |
| macOS (Intel)         | `portui-<version>-macos-x86_64`       |
| Windows (x86_64)      | `portui-<version>-windows-x86_64.exe` |

Each asset is a standalone executable — rename it to `portui` (`portui.exe` on Windows), mark it executable if needed (`chmod +x portui`), and move it somewhere on your `PATH`. Verify the download against the release's `SHA256SUMS.txt`.

### Cargo

```bash
cargo install --git https://github.com/Muimi272/portui.git --locked
```

### Build from source

Requires Rust **1.85+** (the project uses the 2024 edition):

```bash
git clone https://github.com/Muimi272/portui.git
cd portui
cargo build --release
# Binary: target/release/portui (target/release/portui.exe on Windows)
```

## ⌨️ Controls

### Navigation

| Key                   | Action                   |
| --------------------- | ------------------------ |
| `↑` / `↓`             | Scroll one row           |
| `PageUp` / `PageDown` | Scroll one screen        |
| `Home` / `End`        | Jump to first / last row |
| `:`                   | Open the command prompt  |
| `q` or `Ctrl+C`       | Quit                     |

### Commands

Press `:` to enter command mode, then `Enter` to run or `Esc` to cancel. Longer aliases are also accepted in parentheses.

| Command                           | Action                                                                      |
| --------------------------------- | --------------------------------------------------------------------------- |
| `f <keyword>` (`filter`, `find`)  | Fuzzy-filter by port, PID, state, process name, executable, or command line |
| `f`                               | Clear the current filter                                                    |
| `g <PORT>` (`goto`)               | Jump to the first matching port                                             |
| `k <PID>` (`kill`)                | Terminate the process tree for a listed PID                                 |
| `k -p <PORT>` / `k --port <PORT>` | Terminate every listed process bound to a port                              |
| `q`, `quit`, `exit`               | Quit                                                                        |

> **Note:** Killing processes is destructive and irreversible. Port-based kills require the port to be visible in the list (clear any active `f` filter first).

## 🛠️ Development

```bash
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Project layout:

- `src/app` — Terminal UI rendering, state, and key/command handling
- `src/model` — Cross-platform socket and process data structures
- `src/util` — Formatting and system helpers

Releases are cut by pushing a `v*` tag, which triggers [`.github/workflows/release.yml`](.github/workflows/release.yml).

## 🤝 Contributing

Issues and pull requests are welcome. Please run `cargo fmt` and `cargo clippy` before opening a PR.

## 📄 License

MIT. See [LICENSE](LICENSE) for details.
