# agy-quota-pill

[English](README.md) | [繁體中文](README.zh-TW.md) | 简体中文 | [日本語](README.ja.md) | [한국어](README.ko.md)

极轻量、零点击、常驻显示的 Antigravity 模型额度监控工具，支持 **Windows** 与 **macOS**。

直接通过官方 `agy usage --json` CLI（零 token 消耗、不直接读取凭证文件）同时显示 **Gemini** 与 **Claude / GPT** 的 **5 小时与每周剩余额度**及实时重置日期时间／倒计时。

![agy-quota-pill preview](assets/preview.png)

## 主要特性

- **极致轻量**：
  - **Windows**（`windows/`）：纯 **Rust + Win32 + GDI+** 原生实现（单一可执行文件约 316 KB、私有内存约 3–4 MB、待机 CPU 0%、支持 Per-Monitor DPI、不占任务栏也不出现在 `Alt+Tab`）。
  - **macOS**（`mac/`）：纯 **Swift + AppKit** 原生菜单栏常驻显示，自动适配深／浅色模式，并可额外开启桌面悬浮小胶囊。
- **4 组额度一目了然**：同时显示 Gemini（5h ＋ 每周）与 Claude/GPT（5h ＋ 每周），并按剩余比例自动变色（绿 > 40%、黄 16–40%、红 ≤ 15%）。
- **内置 5 种语言**：自动检测系统语言，菜单支持即时切换 **English / 繁體中文 / 简体中文 / 日本語 / 한국어**。
- **完全走官方 CLI**：每 60 秒后台静默执行 `agy usage --json`（不消耗额度），每 30 秒本地更新倒计时。

## 前置要求

请先安装官方 [Antigravity CLI（`agy`）](https://antigravity.google/docs/getting-started) 并登录（会自动共享本地 Antigravity App 的登录状态）：

- **Windows（PowerShell）**：
  ```powershell
  irm https://antigravity.google/cli/install.ps1 | iex
  ```
- **macOS（终端）**：
  ```bash
  curl -fsSL https://antigravity.google/cli/install.sh | bash
  ```

## 快速开始

### Windows（Windows 10 / 11）

- **直接下载**：从 [Releases](../../releases) 下载 `AgyQuotaPill-windows-x64.exe` 双击即可运行。
- **从源码编译**（需安装 Rust）：
  ```powershell
  cd windows
  cargo build --release
  .\target\release\AgyQuotaPill.exe
  ```
- **操作方式**：
  - **鼠标悬停**：直接查看 4 组额度的精确重置时间（无需点击）。
  - **左键拖拽**：自由拖到单屏或多屏任意位置（自动记住坐标）。
  - **滚轮**：实时缩放大小（`0.75x` – `1.80x`）。
  - **右键菜单**（小胶囊或系统托盘图标）：立即刷新、开关 5h／每周重置时间、切换**重置显示格式**（日期时间 `HH:MM`／`MM/DD HH:MM` 或倒计时）、**大小**（`75%`–`180%`）、透明度、语言切换、始终置顶、重置位置、一键「开机自动启动」。

### macOS（macOS 12+）

- **直接下载**：从 [Releases](../../releases) 下载 `AgyQuotaBar-macos-universal.zip`，解压后打开 `AgyQuotaBar.app`。
- **从源码编译**（需安装 Xcode Command Line Tools：`xcode-select --install`）：
  ```bash
  chmod +x mac/install-mac.sh mac/start-mac.command
  ./mac/install-mac.sh
  ```
- **操作方式**：额度常驻显示在顶部菜单栏；点击可查看完整重置时间、切换语言、开启「桌面悬浮小胶囊」或一键「开机自动启动」（LaunchAgent）。

## 开源协议

MIT
