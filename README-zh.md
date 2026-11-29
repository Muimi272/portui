# Portui

`Portui` 是一个键盘驱动的终端界面，用于查看本机 TCP / UDP 套接字及其所属进程。程序每秒刷新一次，显示本地端口、PID、套接字状态、进程名、启动时间（UTC）、运行时长、可执行文件路径和命令行。

_[English](README.md) · 简体中文_

项目使用 Rust、[ratatui](https://github.com/ratatui/ratatui) 和 [crossterm](https://github.com/crossterm-rs/crossterm)。

## 运行要求

- 支持 Rust 2024 edition 的稳定版工具链（Rust 1.85 或更新版本）。
- 支持 raw mode 和备用屏幕的终端。
- 当前用户需要能够查看本机套接字和进程；受操作系统权限限制时，部分进程信息可能不可用。

项目面向 Windows、Linux 和 macOS。套接字枚举及进程终止行为依赖操作系统和当前用户权限。

## 构建与运行

```bash
cargo run --release
```

也可以使用 `cargo build --release` 构建。生成的程序位于 `target/release/portui`（Windows 下为 `portui.exe`）。

## 操作

| 按键                  | 操作            |
| --------------------- | --------------- |
| `↑` / `↓`             | 上下滚动一行    |
| `PageUp` / `PageDown` | 上下滚动一屏    |
| `Home` / `End`        | 跳到首行 / 末行 |
| `:`                   | 打开命令输入框  |
| `q` 或 `Ctrl+C`       | 退出            |

按 `:` 后输入命令，按 `Enter` 执行，按 `Esc` 取消。

| 命令                | 操作                                                  |
| ------------------- | ----------------------------------------------------- |
| `q`、`quit`、`exit` | 退出                                                  |
| `f <关键词>`        | 按端口、PID、状态、进程名、可执行文件或命令行模糊过滤 |
| `f`                 | 清除过滤条件                                          |
| `g <PORT>`          | 滚动到第一个匹配端口                                  |
| `k <PID>`           | 终止列表中该 PID 的进程树                             |
| `k -p <PORT>`       | 终止列表中与指定端口关联的进程                        |

执行终止前，程序会重新检查目标进程的启动时间和可执行文件，避免 PID 被复用后误杀其他进程。结束进程具有破坏性，且可能需要更高权限；使用 `k` 前请确认 PID 和端口。

## 开发

```bash
cargo test
cargo fmt --check
cargo clippy
```

主要代码位于 `src/app`（终端界面）、`src/model`（套接字和进程数据）及 `src/util`（格式化工具）。

## 许可证

MIT，详见 [LICENSE](LICENSE)。
