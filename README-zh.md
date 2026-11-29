<div align="center">

# Portui

**一款高速、键盘驱动的终端界面（TUI）工具，用于实时检查本地 TCP/UDP 套接字并管理其所属进程。**

告别在 `netstat`、`lsof`、`taskkill` 之间来回切换 —— 所有占用端口、归属进程一目了然，全程无需离开键盘即可终止。

[![Release](https://img.shields.io/github/v/release/Muimi272/portui?style=flat-square&color=blue)](https://github.com/Muimi272/portui/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/Muimi272/portui/release.yml?style=flat-square)](https://github.com/Muimi272/portui/actions)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-lightgrey?style=flat-square)](https://github.com/Muimi272/portui/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-green?style=flat-square)](LICENSE)

_[English](README.md) · 简体中文_

</div>

## ✨ 核心特性

- **实时套接字检查** —— 每秒自动刷新，展示本地端口、PID、TCP/UDP 状态、进程名称、UTC 启动时间、运行时长、可执行文件路径及完整命令行。
- **Vim 风格命令行** —— 按下 `:` 即可在不离开键盘的情况下模糊过滤（`f`）、跳转端口（`g`）或终止进程（`k`）。
- **按进程树终止** —— 可终止单个 PID，或终止绑定到某端口的所有进程（含子进程）。
- **跨平台支持** —— 原生支持 Windows、Linux 和 macOS，基于 [ratatui](https://github.com/ratatui/ratatui) 与 [crossterm](https://github.com/crossterm-rs/crossterm) 构建。

## 🚀 快速开始

```bash
# 1. 从 Releases 下载预编译二进制，或直接从源码安装：
cargo install --git https://github.com/Muimi272/portui.git --locked

# 2. 启动
portui
```

> 查看或终止系统级进程占用的套接字可能需要提升权限（Linux/macOS 使用 `sudo`，Windows 以管理员身份运行）。

## 📦 安装方式

### 下载预编译二进制（推荐）

前往 [最新 Release](https://github.com/Muimi272/portui/releases) 下载对应平台的二进制文件：

| 平台                  | 资源                                  |
| --------------------- | ------------------------------------- |
| Linux (x86_64)        | `portui-<version>-linux-x86_64`       |
| macOS (Apple Silicon) | `portui-<version>-macos-aarch64`      |
| macOS (Intel)         | `portui-<version>-macos-x86_64`       |
| Windows (x86_64)      | `portui-<version>-windows-x86_64.exe` |

每个资源都是独立可执行文件 —— 将其重命名为 `portui`（Windows 为 `portui.exe`），必要时赋予执行权限（`chmod +x portui`），移动到 `PATH` 中的目录即可。可用发布页的 `SHA256SUMS.txt` 校验下载文件。

### 通过 Cargo 安装

```bash
cargo install --git https://github.com/Muimi272/portui.git --locked
```

### 从源码构建

需要 Rust **1.85+**（项目使用 2024 Edition）：

```bash
git clone https://github.com/Muimi272/portui.git
cd portui
cargo build --release
# 生成的二进制：target/release/portui（Windows 下为 target/release/portui.exe）
```

## ⌨️ 操作指南

### 导航快捷键

| 按键                  | 功能说明            |
| --------------------- | ------------------- |
| `↑` / `↓`             | 向上 / 向下滚动一行 |
| `PageUp` / `PageDown` | 向上 / 向下翻动一页 |
| `Home` / `End`        | 跳转至首行 / 末行   |
| `:`                   | 打开命令行提示符    |
| `q` 或 `Ctrl+C`       | 退出程序            |

### 命令行指令

按下 `:` 进入命令模式，输入后按 `Enter` 执行，或按 `Esc` 取消。括号内为等价的完整别名。

| 指令                              | 功能说明                                                      |
| --------------------------------- | ------------------------------------------------------------- |
| `f <keyword>` (`filter`, `find`)  | 按端口、PID、状态、进程名、可执行文件路径或命令行进行模糊过滤 |
| `f`                               | 清除当前过滤条件                                              |
| `g <PORT>` (`goto`)               | 跳转至首个匹配的指定端口                                      |
| `k <PID>` (`kill`)                | 终止列表中指定 PID 的进程树                                   |
| `k -p <PORT>` / `k --port <PORT>` | 终止列表中所有绑定到指定端口的进程                            |
| `q`, `quit`, `exit`               | 退出程序                                                      |

> **注意：** 终止进程属于破坏性且不可撤销的操作。按端口终止要求该端口出现在列表中（若存在生效的 `f` 过滤，请先清除）。

## 🛠️ 开发说明

```bash
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

项目结构：

- `src/app` —— 终端界面渲染、应用状态及按键/命令处理
- `src/model` —— 跨平台套接字与进程数据结构
- `src/util` —— 格式化与系统辅助工具

发布流程：推送 `v*` 标签触发 [`.github/workflows/release.yml`](.github/workflows/release.yml)。

## 🤝 参与贡献

欢迎提交 Issue 与 Pull Request。提交 PR 前请先运行 `cargo fmt` 与 `cargo clippy`。

## 📄 开源协议

基于 MIT 协议开源，详情请参阅 [LICENSE](LICENSE)。
