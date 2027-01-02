import Cocoa
import Darwin
import Foundation

// MARK: - Data Models

struct AgyUsageResponse: Decodable {
    let status: String?
    let command: AgyCommand?
}

struct AgyCommand: Decodable {
    let name: String?
    let data: AgyUsageData?
}

struct AgyUsageData: Decodable {
    let groups: [AgyQuotaGroup]?
}

struct AgyQuotaGroup: Decodable {
    let name: String?
    let buckets: [AgyQuotaBucket]?
}

struct AgyQuotaBucket: Decodable {
    let id: String?
    let name: String?
    let window: String?
    let remaining_fraction: Double?
    let reset_time: String?
}

struct QuotaSnapshot {
    var g5hPct: Int?
    var g5hReset: Date?
    var gWkPct: Int?
    var gWkReset: Date?
    var c5hPct: Int?
    var c5hReset: Date?
    var cWkPct: Int?
    var cWkReset: Date?
    var updatedAt: Date?
    var lastError: String?
}

// MARK: - Localization (EN / zh-TW / zh-CN / JA / KO)

enum I18n {
    static let supportedCodes = ["auto", "en", "zh-TW", "zh-CN", "ja", "ko"]

    static func resolve(_ pref: String) -> String {
        if !pref.isEmpty && pref != "auto" {
            return pref
        }
        let primary = (Locale.preferredLanguages.first ?? "en").lowercased()
        if primary.hasPrefix("zh-hant") || primary.hasPrefix("zh-tw") || primary.hasPrefix("zh-hk") || primary.hasPrefix("zh-mo") {
            return "zh-TW"
        }
        if primary.hasPrefix("zh") {
            return "zh-CN"
        }
        if primary.hasPrefix("ja") {
            return "ja"
        }
        if primary.hasPrefix("ko") {
            return "ko"
        }
        return "en"
    }

    static func languageDisplayName(_ code: String, activeLang: String) -> String {
        switch code {
        case "auto": return t(activeLang, "lang.auto")
        case "en": return "English"
        case "zh-TW": return "繁體中文"
        case "zh-CN": return "简体中文"
        case "ja": return "日本語"
        case "ko": return "한국어"
        default: return code
        }
    }

    static func t(_ lang: String, _ key: String) -> String {
        switch lang {
        case "zh-TW":
            switch key {
            case "pill.week": return "週"
            case "tip.title": return "Antigravity 即時額度"
            case "tip.g5h": return "Gemini 5h"
            case "tip.gwk": return "Gemini 每週"
            case "tip.c5h": return "Claude/GPT 5h"
            case "tip.cwk": return "Claude/GPT 每週"
            case "tip.full": return "滿額（尚未計時）"
            case "tip.soon": return "即將重置（%@）"
            case "tip.rem": return "剩餘 %@（%@ 重置）"
            case "tip.lt1m": return "1分內"
            case "tip.status": return "狀態：%@"
            case "tip.updated": return "上次更新：%@"
            case "unit.d": return "%d天"
            case "unit.h": return "%d小時"
            case "unit.m": return "%d分"
            case "menu.refresh": return "立即刷新"
            case "menu.resetInline": return "顯示 5h 重置時間"
            case "menu.weeklyResetInline": return "顯示每週重置時間"
            case "menu.resetFormat": return "重置顯示格式"
            case "menu.resetFormat.datetime": return "日期時間 (01/03 08:26)"
            case "menu.resetFormat.countdown": return "倒數計時 (4h43m / 5d2h)"
            case "menu.floatingPill": return "顯示桌面懸浮小膠囊"
            case "menu.pillSize": return "懸浮條大小"
            case "menu.resetPos": return "重設懸浮條位置"
            case "menu.language": return "語言 / Language"
            case "menu.autostart": return "開機自動啟動"
            case "menu.quit": return "結束"
            case "lang.auto": return "自動（系統語言）"
            case "err.noAgy": return "找不到 agy CLI（請先安裝官方 CLI）"
            case "err.format": return "回傳格式異常"
            case "err.exit": return "查詢失敗 (code %d)"
            default: break
            }

        case "zh-CN":
            switch key {
            case "pill.week": return "周"
            case "tip.title": return "Antigravity 实时额度"
            case "tip.g5h": return "Gemini 5h"
            case "tip.gwk": return "Gemini 每周"
            case "tip.c5h": return "Claude/GPT 5h"
            case "tip.cwk": return "Claude/GPT 每周"
            case "tip.full": return "满额（尚未计时）"
            case "tip.soon": return "即将重置（%@）"
            case "tip.rem": return "剩余 %@（%@ 重置）"
            case "tip.lt1m": return "1分内"
            case "tip.status": return "状态：%@"
            case "tip.updated": return "上次更新：%@"
            case "unit.d": return "%d天"
            case "unit.h": return "%d小时"
            case "unit.m": return "%d分"
            case "menu.refresh": return "立即刷新"
            case "menu.resetInline": return "显示 5h 重置时间"
            case "menu.weeklyResetInline": return "显示每周重置时间"
            case "menu.resetFormat": return "重置显示格式"
            case "menu.resetFormat.datetime": return "日期时间 (01/03 08:26)"
            case "menu.resetFormat.countdown": return "倒计时 (4h43m / 5d2h)"
            case "menu.floatingPill": return "显示桌面悬浮小胶囊"
            case "menu.pillSize": return "悬浮条大小"
            case "menu.resetPos": return "重置悬浮条位置"
            case "menu.language": return "语言 / Language"
            case "menu.autostart": return "开机自动启动"
            case "menu.quit": return "退出"
            case "lang.auto": return "自动（系统语言）"
            case "err.noAgy": return "找不到 agy CLI（请先安装官方 CLI）"
            case "err.format": return "返回格式异常"
            case "err.exit": return "查询失败 (code %d)"
            default: break
            }

        case "ja":
            switch key {
            case "pill.week": return "週"
            case "tip.title": return "Antigravity クォータ状況"
            case "tip.g5h": return "Gemini 5時間"
            case "tip.gwk": return "Gemini 週間"
            case "tip.c5h": return "Claude/GPT 5時間"
            case "tip.cwk": return "Claude/GPT 週間"
            case "tip.full": return "満額（未消費）"
            case "tip.soon": return "まもなくリセット（%@）"
            case "tip.rem": return "残り %@（%@ リセット）"
            case "tip.lt1m": return "1分未満"
            case "tip.status": return "状態：%@"
            case "tip.updated": return "最終更新：%@"
            case "unit.d": return "%d日"
            case "unit.h": return "%d時間"
            case "unit.m": return "%d分"
            case "menu.refresh": return "今すぐ更新"
            case "menu.resetInline": return "5時間リセット表示"
            case "menu.weeklyResetInline": return "週間リセット表示"
            case "menu.resetFormat": return "リセット表示形式"
            case "menu.resetFormat.datetime": return "日時 (01/03 08:26)"
            case "menu.resetFormat.countdown": return "カウントダウン (4h43m / 5d2h)"
            case "menu.floatingPill": return "フローティングバーを表示"
            case "menu.pillSize": return "フローティングサイズ"
            case "menu.resetPos": return "フローティング位置をリセット"
            case "menu.language": return "言語 / Language"
            case "menu.autostart": return "ログイン時に自動起動"
            case "menu.quit": return "終了"
            case "lang.auto": return "自動（システム言語）"
            case "err.noAgy": return "agy CLI が見つかりません"
            case "err.format": return "応答形式が不正です"
            case "err.exit": return "取得失敗 (code %d)"
            default: break
            }

        case "ko":
            switch key {
            case "pill.week": return "주"
            case "tip.title": return "Antigravity 실시간 할당량"
            case "tip.g5h": return "Gemini 5시간"
            case "tip.gwk": return "Gemini 주간"
            case "tip.c5h": return "Claude/GPT 5시간"
            case "tip.cwk": return "Claude/GPT 주간"
            case "tip.full": return "100% (타이머 미시작)"
            case "tip.soon": return "곧 초기화 (%@)"
            case "tip.rem": return "%@ 남음 (%@ 초기화)"
            case "tip.lt1m": return "1분 미만"
            case "tip.status": return "상태: %@"
            case "tip.updated": return "최근 업데이트: %@"
            case "unit.d": return "%d일"
            case "unit.h": return "%d시간"
            case "unit.m": return "%d분"
            case "menu.refresh": return "지금 새로고침"
            case "menu.resetInline": return "5시간 초기화 표시"
            case "menu.weeklyResetInline": return "주간 초기화 표시"
            case "menu.resetFormat": return "초기화 표시 형식"
            case "menu.resetFormat.datetime": return "날짜 및 시간 (01/03 08:26)"
            case "menu.resetFormat.countdown": return "카운트다운 (4h43m / 5d2h)"
            case "menu.floatingPill": return "플로팅 바 표시"
            case "menu.pillSize": return "플로팅 바 크기"
            case "menu.resetPos": return "플로팅 위치 초기화"
            case "menu.language": return "언어 / Language"
            case "menu.autostart": return "로그인 시 자동 시작"
            case "menu.quit": return "종료"
            case "lang.auto": return "자동 (시스템 언어)"
            case "err.noAgy": return "agy CLI를 찾을 수 없습니다"
            case "err.format": return "응답 형식 오류"
            case "err.exit": return "조회 실패 (code %d)"
            default: break
            }

        default:
            break
        }

        // Default: English
        switch key {
        case "pill.week": return "7d"
        case "tip.title": return "Antigravity Live Quota"
        case "tip.g5h": return "Gemini 5h"
        case "tip.gwk": return "Gemini Weekly"
        case "tip.c5h": return "Claude/GPT 5h"
        case "tip.cwk": return "Claude/GPT Weekly"
        case "tip.full": return "Full (timer idle)"
        case "tip.soon": return "Resets soon (%@)"
        case "tip.rem": return "Resets in %@ (%@)"
        case "tip.lt1m": return "<1m"
        case "tip.status": return "Status: %@"
        case "tip.updated": return "Updated: %@"
        case "unit.d": return "%dd"
        case "unit.h": return "%dh"
        case "unit.m": return "%dm"
        case "menu.refresh": return "Refresh Now"
        case "menu.resetInline": return "Show 5h Reset Time"
        case "menu.weeklyResetInline": return "Show Weekly Reset Time"
        case "menu.resetFormat": return "Reset Time Format"
        case "menu.resetFormat.datetime": return "Date & Time (01/03 08:26)"
        case "menu.resetFormat.countdown": return "Countdown (4h43m / 5d2h)"
        case "menu.floatingPill": return "Show Floating Pill"
        case "menu.pillSize": return "Floating Pill Size"
        case "menu.resetPos": return "Reset Floating Position"
        case "menu.language": return "Language"
        case "menu.autostart": return "Start at Login"
        case "menu.quit": return "Quit"
        case "lang.auto": return "Auto (System)"
        case "err.noAgy": return "agy CLI not found"
        case "err.format": return "Unexpected response"
        case "err.exit": return "Query failed (code %d)"
        default: return key
        }
    }
}

// MARK: - Floating Pill Panel

final class FloatingPillPanel: NSPanel {
    private let label = NSTextField(labelWithString: "G 5h --% 7d --%  |  C 5h --% 7d --%")
    private let container = NSView()
    private var leadingConstraint: NSLayoutConstraint!
    private var trailingConstraint: NSLayoutConstraint!
    private var topConstraint: NSLayoutConstraint!
    private var bottomConstraint: NSLayoutConstraint!
    var onPositionChanged: ((NSPoint) -> Void)?

    init() {
        super.init(
            contentRect: NSRect(x: 0, y: 0, width: 290, height: 30),
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        isOpaque = false
        backgroundColor = .clear
        hasShadow = true
        level = .floating
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        isMovableByWindowBackground = true
        hidesOnDeactivate = false

        container.wantsLayer = true
        container.layer?.backgroundColor = NSColor(calibratedRed: 0.08, green: 0.09, blue: 0.11, alpha: 0.92).cgColor
        container.layer?.cornerRadius = 12
        container.layer?.borderWidth = 1
        container.layer?.borderColor = NSColor(calibratedWhite: 1.0, alpha: 0.20).cgColor

        label.isEditable = false
        label.isSelectable = false
        label.isBezeled = false
        label.drawsBackground = false
        label.lineBreakMode = .byClipping
        label.translatesAutoresizingMaskIntoConstraints = false

        container.addSubview(label)
        leadingConstraint = label.leadingAnchor.constraint(equalTo: container.leadingAnchor, constant: 11)
        trailingConstraint = label.trailingAnchor.constraint(equalTo: container.trailingAnchor, constant: -11)
        topConstraint = label.topAnchor.constraint(equalTo: container.topAnchor, constant: 5)
        bottomConstraint = label.bottomAnchor.constraint(equalTo: container.bottomAnchor, constant: -5)
        NSLayoutConstraint.activate([leadingConstraint, trailingConstraint, topConstraint, bottomConstraint])

        contentView = container
    }

    func update(attributedText: NSAttributedString, tooltip: String, scale: CGFloat) {
        let s = max(0.70, min(2.0, scale))
        let padX = round(11.0 * s)
        let padY = round(5.0 * s)
        leadingConstraint.constant = padX
        trailingConstraint.constant = -padX
        topConstraint.constant = padY
        bottomConstraint.constant = -padY
        container.layer?.cornerRadius = round(12.0 * s)

        label.attributedStringValue = attributedText
        container.toolTip = tooltip
        container.layoutSubtreeIfNeeded()
        let fitting = container.fittingSize
        let newSize = NSSize(width: ceil(fitting.width), height: ceil(fitting.height))
        if abs(frame.size.width - newSize.width) > 1 || abs(frame.size.height - newSize.height) > 1 {
            let oldOrigin = frame.origin
            setFrame(NSRect(origin: oldOrigin, size: newSize), display: true)
        }
    }

    override func mouseUp(with event: NSEvent) {
        super.mouseUp(with: event)
        onPositionChanged?(frame.origin)
    }

    func placeDefaultPosition() {
        guard let screen = NSScreen.main else { return }
        let visible = screen.visibleFrame
        let size = container.fittingSize
        let x = visible.maxX - size.width - 14
        let y = visible.minY + 12
        setFrame(NSRect(x: x, y: y, width: ceil(size.width), height: ceil(size.height)), display: true)
    }
}

// MARK: - App Delegate

final class AppDelegate: NSObject, NSApplicationDelegate {
    private var statusItem: NSStatusItem!
    private var pillPanel: FloatingPillPanel?
    private var state = QuotaSnapshot()
    private var agyPath: String?
    private var isPolling = false
    private var pollTimer: Timer?
    private var uiTimer: Timer?
    private var lockFd: Int32 = -1

    private let defaults = UserDefaults.standard
    private let keyShowResetInline = "showResetInline"
    private let keyShowWeeklyResetInline = "showWeeklyResetInline"
    private let keyResetFormat = "resetFormat"
    private let resetFormats: [String] = ["datetime", "countdown"]
    private let keyShowFloatingPill = "showFloatingPill"
    private let keyPillScale = "pillScale"
    private let keyLanguage = "language"
    private let pillScales: [Double] = [0.75, 0.85, 1.0, 1.15, 1.30, 1.50, 1.80]
    private let keyPillX = "pillX"
    private let keyPillY = "pillY"
    private let keyHasPillPos = "hasPillPos"

    private let launchAgentLabel = "com.fluxenith.agy-quota-pill"

    private var showResetInline: Bool {
        get { defaults.object(forKey: keyShowResetInline) as? Bool ?? true }
        set { defaults.set(newValue, forKey: keyShowResetInline) }
    }

    private var showWeeklyResetInline: Bool {
        get { defaults.object(forKey: keyShowWeeklyResetInline) as? Bool ?? true }
        set { defaults.set(newValue, forKey: keyShowWeeklyResetInline) }
    }

    private var resetFormat: String {
        get {
            let v = defaults.string(forKey: keyResetFormat) ?? "datetime"
            return v == "countdown" ? "countdown" : "datetime"
        }
        set { defaults.set(newValue, forKey: keyResetFormat) }
    }

    private var showFloatingPill: Bool {
        get { defaults.object(forKey: keyShowFloatingPill) as? Bool ?? false }
        set { defaults.set(newValue, forKey: keyShowFloatingPill) }
    }

    private var pillScale: Double {
        get {
            let v = defaults.double(forKey: keyPillScale)
            return v > 0 ? max(0.70, min(2.0, v)) : 1.0
        }
        set { defaults.set(max(0.70, min(2.0, newValue)), forKey: keyPillScale) }
    }

    private var languagePref: String {
        get { defaults.string(forKey: keyLanguage) ?? "auto" }
        set { defaults.set(newValue, forKey: keyLanguage) }
    }

    private var activeLang: String {
        I18n.resolve(languagePref)
    }

    private var launchAgentURL: URL {
        FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/LaunchAgents")
            .appendingPathComponent("\(launchAgentLabel).plist")
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.accessory)

        if !acquireSingleInstanceLock() {
            NSApp.terminate(nil)
            return
        }

        agyPath = resolveAgyPath()
        if agyPath == nil {
            state.lastError = I18n.t(activeLang, "err.noAgy")
        }

        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        statusItem.button?.font = NSFont.monospacedDigitSystemFont(ofSize: 12, weight: .semibold)

        if showFloatingPill {
            ensureFloatingPillVisible()
        }

        renderUI()
        pollQuota()

        pollTimer = Timer.scheduledTimer(withTimeInterval: 60.0, repeats: true) { [weak self] _ in
            self?.pollQuota()
        }
        uiTimer = Timer.scheduledTimer(withTimeInterval: 30.0, repeats: true) { [weak self] _ in
            self?.renderUI()
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        pollTimer?.invalidate()
        uiTimer?.invalidate()
        if lockFd >= 0 {
            flock(lockFd, LOCK_UN)
            close(lockFd)
        }
    }

    // MARK: - Single Instance Lock

    private func acquireSingleInstanceLock() -> Bool {
        let supportDir = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/AgyQuotaPill")
        try? FileManager.default.createDirectory(at: supportDir, withIntermediateDirectories: true)
        let lockPath = supportDir.appendingPathComponent("pill.lock").path
        let fd = open(lockPath, O_CREAT | O_RDWR, 0o600)
        if fd < 0 { return true }
        if flock(fd, LOCK_EX | LOCK_NB) != 0 {
            close(fd)
            return false
        }
        lockFd = fd
        return true
    }

    // MARK: - Locate agy CLI

    private func resolveAgyPath() -> String? {
        let home = FileManager.default.homeDirectoryForCurrentUser.path
        var candidates = [
            "\(home)/.local/bin/agy",
            "/opt/homebrew/bin/agy",
            "/usr/local/bin/agy",
            "/usr/bin/agy"
        ]
        if let pathEnv = ProcessInfo.processInfo.environment["PATH"] {
            for dir in pathEnv.split(separator: ":") {
                candidates.append("\(dir)/agy")
            }
        }
        for c in candidates {
            if FileManager.default.isExecutableFile(atPath: c) {
                return c
            }
        }
        return nil
    }

    // MARK: - Quota Polling

    private func pollQuota() {
        if isPolling { return }
        let lang = activeLang
        guard let agy = agyPath ?? resolveAgyPath() else {
            state.lastError = I18n.t(lang, "err.noAgy")
            renderUI()
            return
        }
        agyPath = agy
        isPolling = true

        DispatchQueue.global(qos: .utility).async { [weak self] in
            let proc = Process()
            proc.executableURL = URL(fileURLWithPath: agy)
            proc.arguments = ["usage", "--json"]
            let outPipe = Pipe()
            let errPipe = Pipe()
            proc.standardOutput = outPipe
            proc.standardError = errPipe

            var parsedSnapshot: QuotaSnapshot?
            var errorMsg: String?

            do {
                try proc.run()
                let data = outPipe.fileHandleForReading.readDataToEndOfFile()
                _ = errPipe.fileHandleForReading.readDataToEndOfFile()
                proc.waitUntilExit()

                if proc.terminationStatus == 0, !data.isEmpty {
                    let decoded = try JSONDecoder().decode(AgyUsageResponse.self, from: data)
                    if decoded.status == "SUCCESS", let groups = decoded.command?.data?.groups {
                        var snap = QuotaSnapshot()
                        for g in groups {
                            let gName = (g.name ?? "").lowercased()
                            let isGemini = gName.contains("gemini")
                            let is3p = gName.contains("claude") || gName.contains("gpt") || gName.contains("3p")
                            for b in (g.buckets ?? []) {
                                guard let frac = b.remaining_fraction else { continue }
                                let pct = Int((frac * 100.0).rounded())
                                let reset = Self.parseISO8601(b.reset_time)
                                let win = (b.window ?? "").lowercased()
                                let bid = (b.id ?? "").lowercased()

                                if isGemini || bid.hasPrefix("gemini") {
                                    if win == "5h" || bid.contains("5h") {
                                        snap.g5hPct = pct
                                        snap.g5hReset = reset
                                    } else if win == "weekly" || bid.contains("weekly") {
                                        snap.gWkPct = pct
                                        snap.gWkReset = reset
                                    }
                                } else if is3p || bid.hasPrefix("3p") {
                                    if win == "5h" || bid.contains("5h") {
                                        snap.c5hPct = pct
                                        snap.c5hReset = reset
                                    } else if win == "weekly" || bid.contains("weekly") {
                                        snap.cWkPct = pct
                                        snap.cWkReset = reset
                                    }
                                }
                            }
                        }
                        snap.updatedAt = Date()
                        parsedSnapshot = snap
                    } else {
                        errorMsg = I18n.t(lang, "err.format")
                    }
                } else {
                    errorMsg = String(format: I18n.t(lang, "err.exit"), proc.terminationStatus)
                }
            } catch {
                errorMsg = error.localizedDescription
            }

            DispatchQueue.main.async {
                guard let self = self else { return }
                self.isPolling = false
                if let snap = parsedSnapshot {
                    self.state = snap
                } else if let err = errorMsg {
                    self.state.lastError = err
                }
                self.renderUI()
            }
        }
    }

    // MARK: - Formatting

    private static func parseISO8601(_ str: String?) -> Date? {
        guard let str = str, !str.isEmpty else { return nil }
        let f1 = ISO8601DateFormatter()
        f1.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let d = f1.date(from: str) { return d }
        let f2 = ISO8601DateFormatter()
        f2.formatOptions = [.withInternetDateTime]
        return f2.date(from: str)
    }

    private func shortCountdown(_ date: Date?) -> String {
        guard let date = date else { return "" }
        let secs = date.timeIntervalSinceNow
        if secs <= 0 { return "0m" }
        let totalMins = Int(ceil(secs / 60.0))
        if totalMins >= 1440 {
            let d = totalMins / 1440
            let h = (totalMins % 1440) / 60
            return h > 0 ? "\(d)d\(h)h" : "\(d)d"
        }
        if totalMins >= 60 {
            let h = totalMins / 60
            let m = totalMins % 60
            return m > 0 ? "\(h)h\(m)m" : "\(h)h"
        }
        return "\(max(1, totalMins))m"
    }

    private func shortResetLabel(_ date: Date?, omitDateIfToday: Bool) -> String {
        if resetFormat == "countdown" {
            return shortCountdown(date)
        }
        guard let date = date else { return "" }
        let df = DateFormatter()
        if omitDateIfToday && Calendar.current.isDateInToday(date) {
            df.dateFormat = "HH:mm"
        } else {
            df.dateFormat = "MM/dd HH:mm"
        }
        return df.string(from: date)
    }

    private func fullCountdown(_ date: Date?, lang: String) -> String {
        guard let date = date else { return I18n.t(lang, "tip.full") }
        let df = DateFormatter()
        df.dateFormat = "MM/dd HH:mm"
        let localStr = df.string(from: date)
        let secs = date.timeIntervalSinceNow
        if secs <= 0 { return String(format: I18n.t(lang, "tip.soon"), localStr) }
        let totalMins = Int(secs / 60.0)
        let days = totalMins / 1440
        let hours = (totalMins % 1440) / 60
        let mins = totalMins % 60
        var parts: [String] = []
        if days > 0 { parts.append(String(format: I18n.t(lang, "unit.d"), days)) }
        if hours > 0 { parts.append(String(format: I18n.t(lang, "unit.h"), hours)) }
        if days == 0 && mins > 0 { parts.append(String(format: I18n.t(lang, "unit.m"), mins)) }
        if parts.isEmpty { parts.append(I18n.t(lang, "tip.lt1m")) }
        let sep = (lang == "en" || lang == "ko") ? " " : ""
        return String(format: I18n.t(lang, "tip.rem"), parts.joined(separator: sep), localStr)
    }

    private func quotaColor(_ pct: Int?, forDarkBackground dark: Bool) -> NSColor {
        guard let pct = pct else {
            return dark ? NSColor(calibratedWhite: 0.62, alpha: 1.0) : .secondaryLabelColor
        }
        if pct <= 15 {
            return dark
                ? NSColor(calibratedRed: 0.97, green: 0.44, blue: 0.44, alpha: 1.0)
                : NSColor(calibratedRed: 0.82, green: 0.14, blue: 0.14, alpha: 1.0)
        }
        if pct <= 40 {
            return dark
                ? NSColor(calibratedRed: 0.98, green: 0.80, blue: 0.08, alpha: 1.0)
                : NSColor(calibratedRed: 0.72, green: 0.48, blue: 0.00, alpha: 1.0)
        }
        return dark
            ? NSColor(calibratedRed: 0.29, green: 0.87, blue: 0.50, alpha: 1.0)
            : NSColor(calibratedRed: 0.08, green: 0.58, blue: 0.26, alpha: 1.0)
    }

    private func buildAttributedLine(forDarkBackground dark: Bool, scale: CGFloat = 1.0) -> NSAttributedString {
        let lang = activeLang
        let wkLabel = I18n.t(lang, "pill.week")
        let result = NSMutableAttributedString()
        let boldFont = NSFont.monospacedDigitSystemFont(ofSize: 12.0 * scale, weight: .bold)
        let mutedFont = NSFont.systemFont(ofSize: 10.5 * scale, weight: .regular)
        let mutedColor = dark ? NSColor(calibratedWhite: 0.60, alpha: 1.0) : .secondaryLabelColor
        let sepColor = dark ? NSColor(calibratedWhite: 1.0, alpha: 0.25) : NSColor(calibratedWhite: 0.0, alpha: 0.22)
        let gColor = dark
            ? NSColor(calibratedRed: 0.38, green: 0.65, blue: 0.98, alpha: 1.0)
            : NSColor(calibratedRed: 0.12, green: 0.42, blue: 0.88, alpha: 1.0)
        let cColor = dark
            ? NSColor(calibratedRed: 0.98, green: 0.57, blue: 0.24, alpha: 1.0)
            : NSColor(calibratedRed: 0.82, green: 0.36, blue: 0.05, alpha: 1.0)

        func add(_ text: String, font: NSFont, color: NSColor) {
            result.append(NSAttributedString(string: text, attributes: [
                .font: font,
                .foregroundColor: color
            ]))
        }

        let g5Text = state.g5hPct.map { "\($0)%" } ?? "--%"
        let gwText = state.gWkPct.map { "\($0)%" } ?? "--%"
        let c5Text = state.c5hPct.map { "\($0)%" } ?? "--%"
        let cwText = state.cWkPct.map { "\($0)%" } ?? "--%"

        add("G ", font: boldFont, color: gColor)
        add("5h ", font: mutedFont, color: mutedColor)
        add(g5Text, font: boldFont, color: quotaColor(state.g5hPct, forDarkBackground: dark))
        if showResetInline {
            let s = shortResetLabel(state.g5hReset, omitDateIfToday: true)
            if !s.isEmpty { add(" (\(s))", font: mutedFont, color: mutedColor) }
        }
        add(" \(wkLabel) ", font: mutedFont, color: mutedColor)
        add(gwText, font: boldFont, color: quotaColor(state.gWkPct, forDarkBackground: dark))
        if showWeeklyResetInline {
            let s = shortResetLabel(state.gWkReset, omitDateIfToday: false)
            if !s.isEmpty { add(" (\(s))", font: mutedFont, color: mutedColor) }
        }

        add("  |  ", font: mutedFont, color: sepColor)

        add("C ", font: boldFont, color: cColor)
        add("5h ", font: mutedFont, color: mutedColor)
        add(c5Text, font: boldFont, color: quotaColor(state.c5hPct, forDarkBackground: dark))
        if showResetInline {
            let s = shortResetLabel(state.c5hReset, omitDateIfToday: true)
            if !s.isEmpty { add(" (\(s))", font: mutedFont, color: mutedColor) }
        }
        add(" \(wkLabel) ", font: mutedFont, color: mutedColor)
        add(cwText, font: boldFont, color: quotaColor(state.cWkPct, forDarkBackground: dark))
        if showWeeklyResetInline {
            let s = shortResetLabel(state.cWkReset, omitDateIfToday: false)
            if !s.isEmpty { add(" (\(s))", font: mutedFont, color: mutedColor) }
        }

        return result
    }

    private func buildTooltip() -> String {
        let lang = activeLang
        let g5 = state.g5hPct.map { "\($0)%" } ?? "--%"
        let gw = state.gWkPct.map { "\($0)%" } ?? "--%"
        let c5 = state.c5hPct.map { "\($0)%" } ?? "--%"
        let cw = state.cWkPct.map { "\($0)%" } ?? "--%"
        var lines = [
            I18n.t(lang, "tip.title"),
            "\(I18n.t(lang, "tip.g5h")): \(g5)  \(fullCountdown(state.g5hReset, lang: lang))",
            "\(I18n.t(lang, "tip.gwk")): \(gw)  \(fullCountdown(state.gWkReset, lang: lang))",
            "\(I18n.t(lang, "tip.c5h")): \(c5)  \(fullCountdown(state.c5hReset, lang: lang))",
            "\(I18n.t(lang, "tip.cwk")): \(cw)  \(fullCountdown(state.cWkReset, lang: lang))"
        ]
        if let err = state.lastError {
            lines.append(String(format: I18n.t(lang, "tip.status"), err))
        } else if let updated = state.updatedAt {
            let tf = DateFormatter()
            tf.dateFormat = "HH:mm:ss"
            lines.append(String(format: I18n.t(lang, "tip.updated"), tf.string(from: updated)))
        }
        return lines.joined(separator: "\n")
    }

    // MARK: - UI & Menu

    private func renderUI() {
        let tooltip = buildTooltip()
        if let button = statusItem.button {
            let isDarkBar = button.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
            button.attributedTitle = buildAttributedLine(forDarkBackground: isDarkBar)
            button.toolTip = tooltip
        }
        if let pill = pillPanel, pill.isVisible {
            let sc = CGFloat(pillScale)
            pill.update(
                attributedText: buildAttributedLine(forDarkBackground: true, scale: sc),
                tooltip: tooltip,
                scale: sc
            )
        }
        rebuildMenu()
    }

    private func rebuildMenu() {
        let lang = activeLang
        let menu = NSMenu()

        let g5 = state.g5hPct.map { "\($0)%" } ?? "--%"
        let gw = state.gWkPct.map { "\($0)%" } ?? "--%"
        let c5 = state.c5hPct.map { "\($0)%" } ?? "--%"
        let cw = state.cWkPct.map { "\($0)%" } ?? "--%"

        for line in [
            "\(I18n.t(lang, "tip.g5h")): \(g5)  \(fullCountdown(state.g5hReset, lang: lang))",
            "\(I18n.t(lang, "tip.gwk")): \(gw)  \(fullCountdown(state.gWkReset, lang: lang))",
            "\(I18n.t(lang, "tip.c5h")): \(c5)  \(fullCountdown(state.c5hReset, lang: lang))",
            "\(I18n.t(lang, "tip.cwk")): \(cw)  \(fullCountdown(state.cWkReset, lang: lang))"
        ] {
            let item = NSMenuItem(title: line, action: nil, keyEquivalent: "")
            item.isEnabled = false
            menu.addItem(item)
        }

        if let err = state.lastError {
            let errItem = NSMenuItem(title: "! \(err)", action: nil, keyEquivalent: "")
            errItem.isEnabled = false
            menu.addItem(errItem)
        } else if let updated = state.updatedAt {
            let tf = DateFormatter()
            tf.dateFormat = "HH:mm:ss"
            let tsItem = NSMenuItem(title: String(format: I18n.t(lang, "tip.updated"), tf.string(from: updated)), action: nil, keyEquivalent: "")
            tsItem.isEnabled = false
            menu.addItem(tsItem)
        }

        menu.addItem(NSMenuItem.separator())

        let refreshItem = NSMenuItem(title: I18n.t(lang, "menu.refresh"), action: #selector(handleRefresh), keyEquivalent: "r")
        refreshItem.target = self
        menu.addItem(refreshItem)

        let resetToggle = NSMenuItem(title: I18n.t(lang, "menu.resetInline"), action: #selector(handleToggleResetInline), keyEquivalent: "")
        resetToggle.target = self
        resetToggle.state = showResetInline ? .on : .off
        menu.addItem(resetToggle)

        let weeklyResetToggle = NSMenuItem(title: I18n.t(lang, "menu.weeklyResetInline"), action: #selector(handleToggleWeeklyResetInline), keyEquivalent: "")
        weeklyResetToggle.target = self
        weeklyResetToggle.state = showWeeklyResetInline ? .on : .off
        menu.addItem(weeklyResetToggle)

        let fmtMenuItem = NSMenuItem(title: I18n.t(lang, "menu.resetFormat"), action: nil, keyEquivalent: "")
        let fmtSubmenu = NSMenu()
        for code in resetFormats {
            let key = (code == "countdown") ? "menu.resetFormat.countdown" : "menu.resetFormat.datetime"
            let sub = NSMenuItem(
                title: I18n.t(lang, key),
                action: #selector(handleSelectResetFormat(_:)),
                keyEquivalent: ""
            )
            sub.target = self
            sub.representedObject = code
            sub.state = (resetFormat == code) ? .on : .off
            fmtSubmenu.addItem(sub)
        }
        fmtMenuItem.submenu = fmtSubmenu
        menu.addItem(fmtMenuItem)

        let pillToggle = NSMenuItem(title: I18n.t(lang, "menu.floatingPill"), action: #selector(handleToggleFloatingPill), keyEquivalent: "")
        pillToggle.target = self
        pillToggle.state = showFloatingPill ? .on : .off
        menu.addItem(pillToggle)

        if showFloatingPill {
            let sizeMenuItem = NSMenuItem(title: I18n.t(lang, "menu.pillSize"), action: nil, keyEquivalent: "")
            let sizeSubmenu = NSMenu()
            for sc in pillScales {
                let sub = NSMenuItem(
                    title: "\(Int((sc * 100.0).rounded()))%",
                    action: #selector(handleSelectPillScale(_:)),
                    keyEquivalent: ""
                )
                sub.target = self
                sub.representedObject = NSNumber(value: sc)
                sub.state = abs(pillScale - sc) < 0.03 ? .on : .off
                sizeSubmenu.addItem(sub)
            }
            sizeMenuItem.submenu = sizeSubmenu
            menu.addItem(sizeMenuItem)

            let resetPos = NSMenuItem(title: I18n.t(lang, "menu.resetPos"), action: #selector(handleResetPillPosition), keyEquivalent: "")
            resetPos.target = self
            menu.addItem(resetPos)
        }

        let langMenuItem = NSMenuItem(title: I18n.t(lang, "menu.language"), action: nil, keyEquivalent: "")
        let langSubmenu = NSMenu()
        for code in I18n.supportedCodes {
            let sub = NSMenuItem(
                title: I18n.languageDisplayName(code, activeLang: lang),
                action: #selector(handleSelectLanguage(_:)),
                keyEquivalent: ""
            )
            sub.target = self
            sub.representedObject = code
            sub.state = (languagePref == code) ? .on : .off
            langSubmenu.addItem(sub)
        }
        langMenuItem.submenu = langSubmenu
        menu.addItem(langMenuItem)

        let autoStartToggle = NSMenuItem(title: I18n.t(lang, "menu.autostart"), action: #selector(handleToggleAutoStart), keyEquivalent: "")
        autoStartToggle.target = self
        autoStartToggle.state = isAutoStartEnabled() ? .on : .off
        menu.addItem(autoStartToggle)

        menu.addItem(NSMenuItem.separator())

        let quitItem = NSMenuItem(title: I18n.t(lang, "menu.quit"), action: #selector(handleQuit), keyEquivalent: "q")
        quitItem.target = self
        menu.addItem(quitItem)

        statusItem.menu = menu
    }

    private func ensureFloatingPillVisible() {
        if pillPanel == nil {
            let panel = FloatingPillPanel()
            panel.onPositionChanged = { [weak self] origin in
                guard let self = self else { return }
                self.defaults.set(Double(origin.x), forKey: self.keyPillX)
                self.defaults.set(Double(origin.y), forKey: self.keyPillY)
                self.defaults.set(true, forKey: self.keyHasPillPos)
            }
            pillPanel = panel
            if defaults.bool(forKey: keyHasPillPos) {
                let x = defaults.double(forKey: keyPillX)
                let y = defaults.double(forKey: keyPillY)
                panel.setFrameOrigin(NSPoint(x: x, y: y))
            } else {
                panel.placeDefaultPosition()
            }
        }
        let sc = CGFloat(pillScale)
        pillPanel?.update(
            attributedText: buildAttributedLine(forDarkBackground: true, scale: sc),
            tooltip: buildTooltip(),
            scale: sc
        )
        pillPanel?.orderFrontRegardless()
    }

    // MARK: - LaunchAgent

    private func isAutoStartEnabled() -> Bool {
        FileManager.default.fileExists(atPath: launchAgentURL.path)
    }

    private func setAutoStart(_ enable: Bool) {
        let fm = FileManager.default
        if enable {
            let execPath = Bundle.main.executablePath ?? CommandLine.arguments[0]
            let dir = launchAgentURL.deletingLastPathComponent()
            try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
            let plist = """
            <?xml version="1.0" encoding="UTF-8"?>
            <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
            <plist version="1.0">
            <dict>
                <key>Label</key>
                <string>\(launchAgentLabel)</string>
                <key>ProgramArguments</key>
                <array>
                    <string>\(execPath)</string>
                </array>
                <key>RunAtLoad</key>
                <true/>
            </dict>
            </plist>
            """
            try? plist.write(to: launchAgentURL, atomically: true, encoding: .utf8)
        } else {
            try? fm.removeItem(at: launchAgentURL)
        }
    }

    // MARK: - Actions

    @objc private func handleRefresh() {
        pollQuota()
    }

    @objc private func handleToggleResetInline() {
        showResetInline.toggle()
        renderUI()
    }

    @objc private func handleToggleWeeklyResetInline() {
        showWeeklyResetInline.toggle()
        renderUI()
    }

    @objc private func handleSelectResetFormat(_ sender: NSMenuItem) {
        if let code = sender.representedObject as? String {
            resetFormat = code
            renderUI()
        }
    }

    @objc private func handleToggleFloatingPill() {
        showFloatingPill.toggle()
        if showFloatingPill {
            ensureFloatingPillVisible()
        } else {
            pillPanel?.orderOut(nil)
        }
        renderUI()
    }

    @objc private func handleResetPillPosition() {
        defaults.set(false, forKey: keyHasPillPos)
        pillPanel?.placeDefaultPosition()
    }

    @objc private func handleSelectPillScale(_ sender: NSMenuItem) {
        if let num = sender.representedObject as? NSNumber {
            pillScale = num.doubleValue
            renderUI()
        }
    }

    @objc private func handleSelectLanguage(_ sender: NSMenuItem) {
        if let code = sender.representedObject as? String {
            languagePref = code
            renderUI()
        }
    }

    @objc private func handleToggleAutoStart() {
        setAutoStart(!isAutoStartEnabled())
        rebuildMenu()
    }

    @objc private func handleQuit() {
        NSApp.terminate(nil)
    }
}

// MARK: - Entry Point

let app = NSApplication.shared
let delegate = AppDelegate()
app.delegate = delegate
app.run()
