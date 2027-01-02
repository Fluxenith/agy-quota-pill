# agy-quota-pill

[English](README.md) | [繁體中文](README.zh-TW.md) | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | 한국어

**Windows**와 **macOS**를 지원하는 초경량, 무클릭, 상시 표시 Antigravity 모델 할당량 모니터입니다.

공식 `agy usage --json` CLI만 사용하여(토큰 소모 0, 인증 파일 직접 접근 없음) **Gemini** 및 **Claude / GPT** 모델 그룹의 **5시간 및 주간 잔여 할당량**과 초기화 날짜/시간 또는 카운트다운을 한눈에 보여줍니다.

![agy-quota-pill preview](assets/preview.png)

## 주요 특징

- **극한의 저자원 설계**:
  - **Windows**(`windows/`): 순수 **Rust + Win32 + GDI+** 네이티브 구현(단일 실행 파일 약 316 KB, 프라이빗 메모리 약 3–4 MB, 유휴 CPU 0%, Per-Monitor DPI 지원, 작업 표시줄 및 `Alt+Tab` 미점유).
  - **macOS**(`mac/`): 순수 **Swift + AppKit** 상단 메뉴 막대 상시 표시 앱. 라이트/다크 모드 자동 대응 및 선택형 플로팅 바 지원.
- **4개 할당량 버킷 동시 표시**: Gemini(5시간 + 주간)와 Claude/GPT(5시간 + 주간)를 한 줄에 표시하며 잔여 비율에 따라 자동 색상 변경(초록 > 40%, 노랑 16–40%, 빨강 ≤ 15%).
- **5개 언어 기본 내장**: OS 언어를 자동 감지하며 메뉴에서 **English / 繁體中文 / 简体中文 / 日本語 / 한국어**를 즉시 전환할 수 있습니다.
- **공식 CLI 기반**: 60초마다 백그라운드에서 `agy usage --json`을 조용히 조회(토큰 미소모)하고, 30초마다 로컬에서 카운트다운을 갱신합니다.

## 사전 준비

공식 [Antigravity CLI(`agy`)](https://antigravity.google/docs/getting-started)를 설치하고 로그인하세요(로컬 Antigravity App과 인증이 자동 공유됩니다):

- **Windows (PowerShell)**:
  ```powershell
  irm https://antigravity.google/cli/install.ps1 | iex
  ```
- **macOS (터미널)**:
  ```bash
  curl -fsSL https://antigravity.google/cli/install.sh | bash
  ```

## 빠른 시작

### Windows (Windows 10 / 11)

- **바로 실행**: [Releases](../../releases)에서 `AgyQuotaPill-windows-x64.exe`를 내려받아 더블클릭으로 실행합니다.
- **소스에서 빌드**(Rust 필요):
  ```powershell
  cd windows
  cargo build --release
  .\target\release\AgyQuotaPill.exe
  ```
- **사용법**:
  - **마우스 오버**: 클릭 없이 4개 버킷의 정확한 초기화 시각 확인.
  - **왼쪽 드래그**: 단일/듀얼 모니터 원하는 위치로 이동(위치 자동 저장).
  - **마우스 휠**: 크기 확대/축소(`0.75x` – `1.80x`).
  - **우클릭**(본체 또는 트레이 아이콘): 지금 새로고침, 5시간/주간 초기화 표시 전환, **초기화 표시 형식**(날짜 및 시간 `HH:MM`/`MM/DD HH:MM` 또는 카운트다운), **크기**(`75%`–`180%`), 투명도, 언어 전환, 항상 위에 표시, 위치 초기화, Windows 시작 시 자동 실행.

### macOS (macOS 12+)

- **바로 실행**: [Releases](../../releases)에서 `AgyQuotaBar-macos-universal.zip`을 내려받아 압축 해제 후 `AgyQuotaBar.app`을 실행합니다.
- **소스에서 빌드**(Xcode Command Line Tools 필요: `xcode-select --install`):
  ```bash
  chmod +x mac/install-mac.sh mac/start-mac.command
  ./mac/install-mac.sh
  ```
- **사용법**: 상단 메뉴 막대에 상시 표시되며, 클릭 시 전체 초기화 시각 확인, 언어 변경, 플로팅 바 표시, 로그인 시 자동 시작(LaunchAgent) 설정이 가능합니다.

## 라이선스

MIT
