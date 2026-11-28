# portui

一个用键盘操作的终端 UI，用来查看和管理本机的 **TCP / UDP 端口**：哪个进程占用了端口、已经运行了多久，并且可以不用离开终端就直接结束它。

_[English](README.md) · 简体中文_

使用 Rust 编写，基于 [ratatui](https://github.com/ratatui/ratatui) + [crossterm](https://github.com/crossterm-rs/crossterm)。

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

## 功能特性

- **一个套接字一行**：端口、PID、状态、进程名、启动时间（UTC）、运行时长、可执行文件路径和完整命令行。
- **每秒自动刷新**，无需手动重载。
- **双栈去重**：同一端口 / PID / 状态下的 IPv4 与 IPv6 记录会合并为一行。
- **模糊过滤**：`f chrome` 可以匹配 `Google Chrome`、`chrome.exe`、命令行、PID 或端口；`gb` 甚至能匹配 `git bash`。
- **跳转到端口**：`g 8080` 直接把列表滚动到该端口，并提示匹配到了多少个套接字。
- **结束进程**：既可指定 PID（`k 12844`），也可按端口结束所有相关进程（`k -p 3000`），使用进程树终止方式，避免留下孤儿子进程。
- **Vim 风格命令面板**：按 `:` 输入命令，`Enter` 执行，状态栏始终提示可用命令。
- **中英文混排对齐**：输入框光标定位时会按全角字符宽度计算。
- **安全的终端处理**：退出时恢复 raw 模式和备用屏幕，不会把你的 shell 历史刷掉。

## 平台支持

套接字枚举由 [`netstat2`](https://crates.io/crates/netstat2) 提供，进程终止由 [`kill_tree`](https://crates.io/crates/kill_tree) 提供。

| 平台    | 支持情况             |
| ------- | -------------------- |
| Windows | 支持（主要开发目标） |
| Linux   | 支持                 |
| macOS   | 支持                 |

> 项目使用 Rust **edition 2024**，需要较新的稳定版工具链（1.85+）。

## 安装

### 预编译二进制

推送 `v*` 标签后，GitHub Actions 会自动构建 Linux（x86_64）、macOS（Apple Silicon）和 Windows（x86_64）的压缩包并发布到 **Releases** 页面。下载对应平台的压缩包，解压后直接运行 `portui` 即可。

### 从源码构建

```bash
git clone https://github.com/Muimi272/portui.git
cd portui
cargo build --release
```

生成的可执行文件位于 `target/release/portui`（Windows 下为 `portui.exe`）。

### 直接用 Cargo 运行

```bash
cargo run --release
```

## 使用说明

在任意终端中启动：

```bash
portui
```

按 `:` 打开命令面板，全部操作均可用键盘完成：

| 按键                  | 作用            |
| --------------------- | --------------- |
| `↑` / `↓`             | 上移 / 下移一行 |
| `PageUp` / `PageDown` | 上翻 / 下翻一屏 |
| `Home` / `End`        | 跳到首行 / 末行 |
| `:`                   | 打开命令面板    |
| `q`                   | 退出            |
| `Ctrl+C`              | 任意界面下退出  |

### 命令列表

| 命令                | 说明                                                  |
| ------------------- | ----------------------------------------------------- |
| `q`、`quit`、`exit` | 退出程序                                              |
| `k <PID>`           | 结束指定 PID 的进程（连同其子进程）                   |
| `k -p <PORT>`       | 结束监听 / 占用 `<PORT>` 的所有进程                   |
| `f <关键词>`        | 按端口、PID、状态、进程名、可执行文件或命令行模糊过滤 |
| `f`                 | 清除当前过滤条件                                      |
| `g <PORT>`          | 将列表滚动到使用该端口的第一行                        |

命令面板内：`Enter` 执行，`Esc` 取消。

### 典型流程

1. `:f node` —— 只看 Node.js 相关进程。
2. `:g 5173` —— 直接定位到 Vite 开发服务器。
3. `:k -p 5173` —— 释放端口，然后按 `q` 退出。

## 实现原理

```
src/
├── main.rs        # 入口：创建 App 并运行
├── lib.rs         # 库根，导出 app / model / util
├── app/
│   ├── mod.rs     # TUI：事件循环、按键处理、表格渲染、过滤
│   └── tests.rs   # 单元测试：过滤、滚动、命令、渲染快照
├── model/
│   └── mod.rs     # 套接字扫描（netstat2 + sysinfo）与进程终止
└── util/
    └── mod.rs     # 时长格式化工具
```

1. `Monitor::scan` 通过 `netstat2` 枚举 IPv4/IPv6、TCP/UDP 套接字。
2. 对每个套接字关联的 PID，用 `sysinfo` 取出进程名、启动时间、运行时长、可执行文件和命令行。
3. `App` 每秒刷新一次快照，套用当前过滤条件，按 端口 → PID → 状态 排序，再用 `ratatui` 渲染可见窗口。
4. 结束进程调用 `kill_tree`，终止整棵进程树，而不是只杀掉单个 PID。

## 开发

```bash
cargo test          # 单元测试 + 渲染快照测试
cargo fmt           # 格式化
cargo clippy        # 静态检查
```

测试覆盖了模糊匹配、宽字符宽度、Unix 时间戳转 UTC、过滤与滚动边界、命令参数错误处理，以及表格与命令弹窗的渲染快照。

## 许可证

本项目基于 [MIT License](LICENSE) 发布，版权归 Muimi272 (c) 2026 所有。
