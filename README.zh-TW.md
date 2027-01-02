# agy-quota-pill

[English](README.md) | 繁體中文 | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

極輕量、0 點擊、常駐顯示的 Antigravity 模型額度監控工具，支援 **Windows** 與 **macOS**。

直接透過官方 `agy usage --json` CLI（零 token 消耗、不直接讀取憑證檔）同時顯示 **Gemini** 與 **Claude / GPT** 的 **5 小時與每週剩餘額度**及即時重置日期時間／倒數。

![agy-quota-pill preview](assets/preview.png)

## 主要特色

- **極致輕量**：
  - **Windows**（`windows/`）：純 **Rust + Win32 + GDI+** 原生實作（單一執行檔約 316 KB、私有記憶體約 3–4 MB、待機 CPU 0%、支援 Per-Monitor DPI、不佔工作列也不出現於 `Alt+Tab`）。
  - **macOS**（`mac/`）：純 **Swift + AppKit** 原生選單列常駐顯示，自動適配深／淺色模式，並可額外開啟桌面懸浮小膠囊。
- **4 組額度一次看全**：同時顯示 Gemini（5h ＋ 每週）與 Claude/GPT（5h ＋ 每週），並依剩餘比例自動變色（綠 > 40%、黃 16–40%、紅 ≤ 15%）。
- **內建 5 種語言**：自動偵測系統語言，選單支援即時切換 **English / 繁體中文 / 简体中文 / 日本語 / 한국어**。
- **完全走官方 CLI**：每 60 秒背景靜默執行 `agy usage --json`（不耗額度），每 30 秒本機更新倒數計時。

## 前置需求

請先安裝官方 [Antigravity CLI（`agy`）](https://antigravity.google/docs/getting-started) 並登入（會自動共用本機 Antigravity App 的登入狀態）：

- **Windows（PowerShell）**：
  ```powershell
  irm https://antigravity.google/cli/install.ps1 | iex
  ```
- **macOS（終端機）**：
  ```bash
  curl -fsSL https://antigravity.google/cli/install.sh | bash
  ```

## 快速開始

### Windows（Windows 10 / 11）

- **直接下載**：從 [Releases](../../releases) 下載 `AgyQuotaPill-windows-x64.exe` 雙擊即可啟動。
- **從原始碼編譯**（需安裝 Rust）：
  ```powershell
  cd windows
  cargo build --release
  .\target\release\AgyQuotaPill.exe
  ```
- **操作方式**：
  - **滑鼠懸停**：直接檢視 4 組額度的精確重置時間（免點擊）。
  - **左鍵拖曳**：自由移到單螢幕或多螢幕任意位置（自動記憶座標）。
  - **滾輪**：即時縮放大小（`0.75x` – `1.80x`）。
  - **右鍵選單**（小膠囊或系統匣圖示）：立即刷新、開關 5h／每週重置時間、切換**重置顯示格式**（日期時間 `HH:MM`／`MM/DD HH:MM` 或倒數計時）、**大小**（`75%`–`180%`）、透明度、語言切換、永遠置頂、重設位置、一鍵「開機自動啟動」。

### macOS（macOS 12+）

- **直接下載**：從 [Releases](../../releases) 下載 `AgyQuotaBar-macos-universal.zip`，解壓後開啟 `AgyQuotaBar.app`。
- **從原始碼編譯**（需安裝 Xcode Command Line Tools：`xcode-select --install`）：
  ```bash
  chmod +x mac/install-mac.sh mac/start-mac.command
  ./mac/install-mac.sh
  ```
- **操作方式**：額度直接常駐在頂部選單列；點選可看完整重置時間、切換語言、開啟「桌面懸浮小膠囊」或一鍵「開機自動啟動」（LaunchAgent）。

## 授權條款

MIT
