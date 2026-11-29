# Portui

`Portui` is a keyboard-driven terminal UI for inspecting local TCP and UDP sockets and their owning processes. It refreshes the list every second and displays the local port, PID, socket state, process name, start time (UTC), runtime, executable path, and command line.

_English · [简体中文](README-zh.md)_

Built with Rust, [ratatui](https://github.com/ratatui/ratatui), and [crossterm](https://github.com/crossterm-rs/crossterm).

## Requirements

- Rust stable with edition 2024 support (Rust 1.85 or newer).
- A terminal that supports raw mode and the alternate screen.
- Local process and socket visibility. Some process details may be unavailable due to operating-system permissions.

The application targets Windows, Linux, and macOS. Socket enumeration and process termination behavior depend on the operating system and the permissions of the current user.

## Build and run

```bash
cargo run --release
```

Or build the executable with `cargo build --release`. The resulting binary is `target/release/portui` (`portui.exe` on Windows).

## Controls

| Key                   | Action                     |
| --------------------- | -------------------------- |
| `↑` / `↓`             | Scroll one row             |
| `PageUp` / `PageDown` | Scroll one screen          |
| `Home` / `End`        | Go to the first / last row |
| `:`                   | Open the command prompt    |
| `q` or `Ctrl+C`       | Quit                       |

Enter a command after pressing `:`. Press `Enter` to run it or `Esc` to cancel.

| Command             | Action                                                                      |
| ------------------- | --------------------------------------------------------------------------- |
| `q`, `quit`, `exit` | Quit                                                                        |
| `f <keyword>`       | Fuzzy-filter by port, PID, state, process name, executable, or command line |
| `f`                 | Clear the filter                                                            |
| `g <PORT>`          | Scroll to the first matching port                                           |
| `k <PID>`           | Terminate the process tree for a listed PID                                 |
| `k -p <PORT>`       | Terminate listed processes associated with a port                           |

Termination checks the current process start time and executable against the selected process before acting, to avoid killing a different process after PID reuse. Terminating processes is destructive and may require elevated permissions; inspect the selected PID and port before using `k`.

## Development

```bash
cargo test
cargo fmt --check
cargo clippy
```

The source is organized under `src/app` (terminal UI), `src/model` (socket and process data), and `src/util` (formatting helpers).

## License

MIT. See [LICENSE](LICENSE).
