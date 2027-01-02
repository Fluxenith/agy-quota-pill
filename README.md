# agy-quota-pill

English | [繁體中文](README.zh-TW.md) | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

Ultra-lightweight, zero-click, always-visible Antigravity model quota monitor for **Windows** and **macOS**.

Displays remaining **5-hour** and **weekly** quotas (with inline reset date/time or live countdowns) for both **Gemini** and **Claude / GPT** model groups, backed exclusively by the official `agy usage --json` CLI (zero token usage, no direct credential file reading).

![agy-quota-pill preview](assets/preview.png)

## Highlights

- **Ultra-low footprint**:
  - **Windows** (`windows/`): Pure **Rust + Win32 + GDI+** layered window (~316 KB single `.exe`, ~3–4 MB private memory, 0% idle CPU, Per-Monitor DPI v2 aware, hidden from `Alt+Tab` and taskbar).
  - **macOS** (`mac/`): Pure **Swift + AppKit** menu bar indicator with automatic light/dark mode contrast and an optional floating desktop pill.
- **All four quota buckets at a glance**: Simultaneously shows Gemini (`5h` + `Weekly`) and Claude/GPT (`5h` + `Weekly`) with color-coded thresholds (green > 40%, amber 16–40%, red ≤ 15%).
- **5 built-in languages**: Auto-detects system language and supports live switching between **English**, **繁體中文**, **简体中文**, **日本語**, and **한국어**.
- **Official CLI data source**: Queries `agy usage --json` silently every 60s in the background (0 tokens spent) and updates countdowns locally every 30s.

## Prerequisites

Install the official [Antigravity CLI (`agy`)](https://antigravity.google/docs/getting-started) and sign in (shares authentication automatically with the local Antigravity App):

- **Windows (PowerShell)**:
  ```powershell
  irm https://antigravity.google/cli/install.ps1 | iex
  ```
- **macOS (Terminal)**:
  ```bash
  curl -fsSL https://antigravity.google/cli/install.sh | bash
  ```

## Quick Start

### Windows (Windows 10 / 11)

- **Prebuilt**: Download `AgyQuotaPill-windows-x64.exe` from [Releases](../../releases) and double-click to run.
- **Build from source** (requires Rust):
  ```powershell
  cd windows
  cargo build --release
  .\target\release\AgyQuotaPill.exe
  ```
- **Controls**:
  - **Hover**: View full local reset timestamps for all 4 buckets.
  - **Left-drag**: Move anywhere across single or multi-monitor setups (position saved automatically).
  - **Mouse wheel**: Scale size (`0.75x` – `1.80x`).
  - **Right-click** (pill or tray icon): Refresh now, toggle 5h/weekly reset times, switch **reset time format** (`Date & Time` `HH:MM` / `MM/DD HH:MM` vs `Countdown`), **size** (`75%`–`180%`), opacity, language, always-on-top, reset position, or one-click **Start with Windows**.

### macOS (macOS 12+)

- **Prebuilt**: Download `AgyQuotaBar-macos-universal.zip` from [Releases](../../releases), unzip, and open `AgyQuotaBar.app`.
- **Build from source** (requires Xcode Command Line Tools: `xcode-select --install`):
  ```bash
  chmod +x mac/install-mac.sh mac/start-mac.command
  ./mac/install-mac.sh
  ```
- **Controls**: Quota stays permanently visible in the top menu bar. Click it to view full reset times, switch language, enable the optional **Floating Pill**, or toggle **Start at Login** (LaunchAgent).

## Repository Structure

```text
agy-quota-pill/
├── windows/
│   ├── Cargo.toml             # Pure Rust Win32/GDI+ crate
│   └── src/
│       ├── main.rs            # Window loop, tray icon, menu, autostart, polling
│       ├── gdip.rs            # Per-pixel alpha rounded glass pill renderer
│       ├── quota.rs           # Official `agy usage --json` parser & time math
│       └── i18n.rs            # EN / zh-TW / zh-CN / JA / KO localization
├── mac/
│   ├── AgyQuotaBar.swift      # Native Swift + AppKit menu bar & floating pill
│   ├── install-mac.sh         # One-step macOS builder & installer
│   └── start-mac.command      # Finder double-clickable launcher
├── .github/workflows/
│   └── release.yml            # Automated Windows & macOS release builds
├── LICENSE
└── README.md
```

## License

MIT
