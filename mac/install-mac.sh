#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
APP_NAME="AgyQuotaBar"
APP_BUNDLE="${HOME}/Applications/${APP_NAME}.app"
MACOS_DIR="${APP_BUNDLE}/Contents/MacOS"

echo "==> Checking Antigravity CLI (agy)..."
if ! command -v agy >/dev/null 2>&1 && [[ ! -x "${HOME}/.local/bin/agy" ]]; then
  echo "Antigravity CLI not found. Installing..."
  curl -fsSL https://antigravity.google/cli/install.sh | bash
fi

echo "==> Checking Swift compiler..."
if ! command -v swiftc >/dev/null 2>&1; then
  echo "Error: swiftc not found. Please install Xcode Command Line Tools first:"
  echo "  xcode-select --install"
  exit 1
fi

echo "==> Building ${APP_NAME}.app..."
mkdir -p "${MACOS_DIR}"
swiftc -O -framework Cocoa "${SCRIPT_DIR}/AgyQuotaBar.swift" -o "${MACOS_DIR}/${APP_NAME}"

cat > "${APP_BUNDLE}/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>AgyQuotaBar</string>
    <key>CFBundleIdentifier</key>
    <string>com.fluxenith.agy-quota-pill</string>
    <key>CFBundleName</key>
    <string>AgyQuotaBar</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0.0</string>
    <key>LSUIElement</key>
    <true/>
</dict>
</plist>
PLIST

echo "==> Restarting ${APP_NAME}..."
pkill -x "${APP_NAME}" 2>/dev/null || true
open "${APP_BUNDLE}"

echo "✅ Installed and launched: ${APP_BUNDLE}"
echo "Tip: Click the quota text in your top menu bar to enable '開機自動啟動' or the floating pill."
