# agy-quota-pill

[English](README.md) | [繁體中文](README.zh-TW.md) | [简体中文](README.zh-CN.md) | 日本語 | [한국어](README.ko.md)

**Windows** および **macOS** 向けの、超軽量・クリック不要・常時表示 Antigravity モデルクォータモニターです。

公式の `agy usage --json` CLI のみを使用し（トークン消費ゼロ・認証情報ファイルの直接読み取りなし）、**Gemini** と **Claude / GPT** 両グループの **5時間枠および週間枠の残りクォータ** とリセット日時／カウントダウンをリアルタイムで表示します。

![agy-quota-pill preview](assets/preview.png)

## 主な特徴

- **極めて軽量なリソース消費**：
  - **Windows**（`windows/`）：純粋な **Rust + Win32 + GDI+** ネイティブ実装（単一バイナリ約 316 KB、プライベートメモリ約 3–4 MB、待機時 CPU 0%、Per-Monitor DPI 対応、タスクバーや `Alt+Tab` を占有しません）。
  - **macOS**（`mac/`）：純粋な **Swift + AppKit** メニューバー常駐アプリ。ライト／ダークモード自動対応、オプションのデスクトップ・フローティングバー付き。
- **4 つのクォータ枠を一目で把握**：Gemini（5時間＋週間）と Claude/GPT（5時間＋週間）を同時表示し、残量に応じて自動で色分けします（緑 > 40%、黄 16–40%、赤 ≤ 15%）。
- **5 言語対応**：OS 言語を自動検出し、メニューから **English / 繁體中文 / 简体中文 / 日本語 / 한국어** を即時切り替え可能。
- **公式 CLI ベース**：60 秒ごとにバックグラウンドで `agy usage --json` を静かに取得し、30 秒ごとにカウントダウンをローカル更新します。

## 前提条件

公式の [Antigravity CLI（`agy`）](https://antigravity.google/docs/getting-started) をインストールしてサインインしてください（ローカルの Antigravity App と認証が自動共有されます）：

- **Windows（PowerShell）**：
  ```powershell
  irm https://antigravity.google/cli/install.ps1 | iex
  ```
- **macOS（ターミナル）**：
  ```bash
  curl -fsSL https://antigravity.google/cli/install.sh | bash
  ```

## クイックスタート

### Windows（Windows 10 / 11）

- **ビルド済みバイナリ**：[Releases](../../releases) から `AgyQuotaPill-windows-x64.exe` をダウンロードしてダブルクリックで起動します。
- **ソースからビルド**（Rust が必要）：
  ```powershell
  cd windows
  cargo build --release
  .\target\release\AgyQuotaPill.exe
  ```
- **操作方法**：
  - **ホバー**：4 枠の詳細なリセット時刻をツールチップで表示（クリック不要）。
  - **左ドラッグ**：マルチモニターを含む任意の位置へ移動（位置は自動保存）。
  - **マウスホイール**：拡大・縮小（`0.75x` – `1.80x`）。
  - **右クリック**（本体またはタスクトレイ）：今すぐ更新、5時間／週間リセット表示切替、**リセット表示形式**（日時 `HH:MM`／`MM/DD HH:MM` またはカウントダウン）、**サイズ**（`75%`–`180%`）、不透明度、言語切替、常に手前に表示、位置リセット、Windows 起動時の自動開始。

### macOS（macOS 12 以降）

- **ビルド済みアプリ**：[Releases](../../releases) から `AgyQuotaBar-macos-universal.zip` をダウンロードして展開し、`AgyQuotaBar.app` を起動します。
- **ソースからビルド**（Xcode Command Line Tools が必要：`xcode-select --install`）：
  ```bash
  chmod +x mac/install-mac.sh mac/start-mac.command
  ./mac/install-mac.sh
  ```
- **操作方法**：上部メニューバーに常時表示されます。クリックすると詳細リセット時刻の確認、言語切替、フローティングバーの表示、ログイン時自動起動（LaunchAgent）の設定ができます。

## ライセンス

MIT
