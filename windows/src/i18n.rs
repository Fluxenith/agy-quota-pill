use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    ZhTw,
    ZhCn,
    Ja,
    Ko,
}

pub const SUPPORTED_CODES: &[&str] = &["auto", "en", "zh-TW", "zh-CN", "ja", "ko"];

pub fn resolve_lang(pref: &str) -> Lang {
    match pref {
        "en" => Lang::En,
        "zh-TW" => Lang::ZhTw,
        "zh-CN" => Lang::ZhCn,
        "ja" => Lang::Ja,
        "ko" => Lang::Ko,
        _ => detect_system_lang(),
    }
}

pub fn detect_system_lang() -> Lang {
    let lcid = unsafe { GetUserDefaultUILanguage() };
    let primary = lcid & 0x03FF;
    let sub = (lcid >> 10) & 0x3F;
    match primary {
        0x04 => {
            // 0x02 = PRC (Simplified), 0x04 = Singapore (Simplified)
            if sub == 0x02 || sub == 0x04 {
                Lang::ZhCn
            } else {
                Lang::ZhTw
            }
        }
        0x11 => Lang::Ja,
        0x12 => Lang::Ko,
        _ => Lang::En,
    }
}

pub fn lang_display_name(code: &str, active: Lang) -> &'static str {
    match code {
        "auto" => t(active, "lang.auto"),
        "en" => "English",
        "zh-TW" => "繁體中文",
        "zh-CN" => "简体中文",
        "ja" => "日本語",
        "ko" => "한국어",
        _ => "English",
    }
}

pub fn weekly_font_family(lang: Lang) -> &'static str {
    match lang {
        Lang::ZhTw => "Microsoft JhengHei UI",
        Lang::ZhCn => "Microsoft YaHei UI",
        Lang::Ja => "Yu Gothic UI",
        Lang::Ko => "Malgun Gothic",
        Lang::En => "Segoe UI",
    }
}

pub fn t(lang: Lang, key: &str) -> &'static str {
    match lang {
        Lang::ZhTw => match key {
            "pill.week" => "週",
            "tip.title" => "Antigravity 即時額度",
            "tip.g5h" => "Gemini 5h",
            "tip.gwk" => "Gemini 每週",
            "tip.c5h" => "Claude/GPT 5h",
            "tip.cwk" => "Claude/GPT 每週",
            "tip.full" => "滿額（尚未計時）",
            "tip.lt1m" => "1分內",
            "tip.loading" => "正在查詢額度…",
            "tip.hint" => "左鍵拖曳移動 · 滾輪縮放 · 右鍵開啟選單",
            "menu.refresh" => "立即刷新",
            "menu.resetInline" => "顯示 5h 重置時間",
            "menu.weeklyResetInline" => "顯示每週重置時間",
            "menu.resetFormat" => "重置顯示格式",
            "menu.resetFormat.datetime" => "日期時間 (01/03 08:26)",
            "menu.resetFormat.countdown" => "倒數計時 (4h43m / 5d2h)",
            "menu.topmost" => "永遠置頂",
            "menu.opacity" => "透明度",
            "menu.size" => "大小",
            "menu.language" => "語言 / Language",
            "menu.resetPos" => "重設位置（右下角）",
            "menu.autostart" => "開機自動啟動",
            "menu.toggle" => "隱藏 / 顯示小膠囊",
            "menu.exit" => "結束",
            "lang.auto" => "自動（系統語言）",
            "err.noAgy" => "找不到 agy.exe，請先安裝 Antigravity CLI：\nirm https://antigravity.google/cli/install.ps1 | iex",
            "err.start" => "查詢啟動失敗",
            "err.format" => "回傳格式異常",
            "err.parse" => "解析失敗",
            _ => "",
        },
        Lang::ZhCn => match key {
            "pill.week" => "周",
            "tip.title" => "Antigravity 实时额度",
            "tip.g5h" => "Gemini 5h",
            "tip.gwk" => "Gemini 每周",
            "tip.c5h" => "Claude/GPT 5h",
            "tip.cwk" => "Claude/GPT 每周",
            "tip.full" => "满额（尚未计时）",
            "tip.lt1m" => "1分内",
            "tip.loading" => "正在查询额度…",
            "tip.hint" => "左键拖拽移动 · 滚轮缩放 · 右键打开菜单",
            "menu.refresh" => "立即刷新",
            "menu.resetInline" => "显示 5h 重置时间",
            "menu.weeklyResetInline" => "显示每周重置时间",
            "menu.resetFormat" => "重置显示格式",
            "menu.resetFormat.datetime" => "日期时间 (01/03 08:26)",
            "menu.resetFormat.countdown" => "倒计时 (4h43m / 5d2h)",
            "menu.topmost" => "始终置顶",
            "menu.opacity" => "透明度",
            "menu.size" => "大小",
            "menu.language" => "语言 / Language",
            "menu.resetPos" => "重置位置（右下角）",
            "menu.autostart" => "开机自动启动",
            "menu.toggle" => "隐藏 / 显示小胶囊",
            "menu.exit" => "退出",
            "lang.auto" => "自动（系统语言）",
            "err.noAgy" => "找不到 agy.exe，请先安装 Antigravity CLI：\nirm https://antigravity.google/cli/install.ps1 | iex",
            "err.start" => "查询启动失败",
            "err.format" => "返回格式异常",
            "err.parse" => "解析失败",
            _ => "",
        },
        Lang::Ja => match key {
            "pill.week" => "週",
            "tip.title" => "Antigravity クォータ状況",
            "tip.g5h" => "Gemini 5時間",
            "tip.gwk" => "Gemini 週間",
            "tip.c5h" => "Claude/GPT 5時間",
            "tip.cwk" => "Claude/GPT 週間",
            "tip.full" => "満額（未消費）",
            "tip.lt1m" => "1分未満",
            "tip.loading" => "クォータを取得中…",
            "tip.hint" => "左ドラッグで移動 · ホイールで拡大縮小 · 右クリックでメニュー",
            "menu.refresh" => "今すぐ更新",
            "menu.resetInline" => "5時間リセット表示",
            "menu.weeklyResetInline" => "週間リセット表示",
            "menu.resetFormat" => "リセット表示形式",
            "menu.resetFormat.datetime" => "日時 (01/03 08:26)",
            "menu.resetFormat.countdown" => "カウントダウン (4h43m / 5d2h)",
            "menu.topmost" => "常に手前に表示",
            "menu.opacity" => "不透明度",
            "menu.size" => "サイズ",
            "menu.language" => "言語 / Language",
            "menu.resetPos" => "位置をリセット（右下）",
            "menu.autostart" => "Windows起動時に自動開始",
            "menu.toggle" => "表示 / 非表示",
            "menu.exit" => "終了",
            "lang.auto" => "自動（システム言語）",
            "err.noAgy" => "agy.exe が見つかりません。Antigravity CLI をインストールしてください：\nirm https://antigravity.google/cli/install.ps1 | iex",
            "err.start" => "取得の開始に失敗しました",
            "err.format" => "応答形式が不正です",
            "err.parse" => "解析に失敗しました",
            _ => "",
        },
        Lang::Ko => match key {
            "pill.week" => "주",
            "tip.title" => "Antigravity 실시간 할당량",
            "tip.g5h" => "Gemini 5시간",
            "tip.gwk" => "Gemini 주간",
            "tip.c5h" => "Claude/GPT 5시간",
            "tip.cwk" => "Claude/GPT 주간",
            "tip.full" => "100% (타이머 미시작)",
            "tip.lt1m" => "1분 미만",
            "tip.loading" => "할당량 조회 중…",
            "tip.hint" => "왼쪽 드래그로 이동 · 휠로 크기 조절 · 우클릭 메뉴",
            "menu.refresh" => "지금 새로고침",
            "menu.resetInline" => "5시간 초기화 표시",
            "menu.weeklyResetInline" => "주간 초기화 표시",
            "menu.resetFormat" => "초기화 표시 형식",
            "menu.resetFormat.datetime" => "날짜 및 시간 (01/03 08:26)",
            "menu.resetFormat.countdown" => "카운트다운 (4h43m / 5d2h)",
            "menu.topmost" => "항상 위에 표시",
            "menu.opacity" => "투명도",
            "menu.size" => "크기",
            "menu.language" => "언어 / Language",
            "menu.resetPos" => "위치 초기화 (우하단)",
            "menu.autostart" => "Windows 시작 시 자동 실행",
            "menu.toggle" => "표시 / 숨기기",
            "menu.exit" => "종료",
            "lang.auto" => "자동 (시스템 언어)",
            "err.noAgy" => "agy.exe를 찾을 수 없습니다. Antigravity CLI를 먼저 설치하세요:\nirm https://antigravity.google/cli/install.ps1 | iex",
            "err.start" => "조회 시작 실패",
            "err.format" => "응답 형식 오류",
            "err.parse" => "파싱 실패",
            _ => "",
        },
        Lang::En => match key {
            "pill.week" => "7d",
            "tip.title" => "Antigravity Live Quota",
            "tip.g5h" => "Gemini 5h",
            "tip.gwk" => "Gemini Weekly",
            "tip.c5h" => "Claude/GPT 5h",
            "tip.cwk" => "Claude/GPT Weekly",
            "tip.full" => "Full (timer idle)",
            "tip.lt1m" => "<1m",
            "tip.loading" => "Fetching quota...",
            "tip.hint" => "Drag to move · Scroll to resize · Right-click for menu",
            "menu.refresh" => "Refresh Now",
            "menu.resetInline" => "Show 5h Reset Time",
            "menu.weeklyResetInline" => "Show Weekly Reset Time",
            "menu.resetFormat" => "Reset Time Format",
            "menu.resetFormat.datetime" => "Date & Time (01/03 08:26)",
            "menu.resetFormat.countdown" => "Countdown (4h43m / 5d2h)",
            "menu.topmost" => "Always on Top",
            "menu.opacity" => "Opacity",
            "menu.size" => "Size",
            "menu.language" => "Language",
            "menu.resetPos" => "Reset Position (Bottom-Right)",
            "menu.autostart" => "Start with Windows",
            "menu.toggle" => "Hide / Show Pill",
            "menu.exit" => "Exit",
            "lang.auto" => "Auto (System)",
            "err.noAgy" => "Cannot find agy.exe. Please install Antigravity CLI first:\nirm https://antigravity.google/cli/install.ps1 | iex",
            "err.start" => "Failed to start query",
            "err.format" => "Unexpected response",
            "err.parse" => "Parse error",
            _ => "",
        },
    }
}

pub fn fmt_status(lang: Lang, err: &str) -> String {
    match lang {
        Lang::ZhTw => format!("狀態：{err}"),
        Lang::ZhCn => format!("状态：{err}"),
        Lang::Ja => format!("状態：{err}"),
        Lang::Ko => format!("상태: {err}"),
        Lang::En => format!("Status: {err}"),
    }
}

pub fn fmt_updated(lang: Lang, hhmmss: &str, secs: u32) -> String {
    match lang {
        Lang::ZhTw => format!("更新於：{hhmmss}（每 {secs} 秒自動更新）"),
        Lang::ZhCn => format!("更新于：{hhmmss}（每 {secs} 秒自动更新）"),
        Lang::Ja => format!("更新：{hhmmss}（{secs}秒ごとに自動更新）"),
        Lang::Ko => format!("업데이트: {hhmmss} ({secs}초마다 자동 갱신)"),
        Lang::En => format!("Updated: {hhmmss} (auto every {secs}s)"),
    }
}

pub fn fmt_exit_err(lang: Lang, code: i32) -> String {
    match lang {
        Lang::ZhTw => format!("查詢失敗 (code {code})"),
        Lang::ZhCn => format!("查询失败 (code {code})"),
        Lang::Ja => format!("取得失敗 (code {code})"),
        Lang::Ko => format!("조회 실패 (code {code})"),
        Lang::En => format!("Query failed (code {code})"),
    }
}

pub fn fmt_reset_soon(lang: Lang, local: &str) -> String {
    match lang {
        Lang::ZhTw => format!("即將重置（{local}）"),
        Lang::ZhCn => format!("即将重置（{local}）"),
        Lang::Ja => format!("まもなくリセット（{local}）"),
        Lang::Ko => format!("곧 초기화 ({local})"),
        Lang::En => format!("Resets soon ({local})"),
    }
}

pub fn fmt_reset_rem(lang: Lang, days: i64, hours: i64, mins: i64, local: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if days > 0 {
        parts.push(match lang {
            Lang::ZhTw | Lang::ZhCn => format!("{days}天"),
            Lang::Ja => format!("{days}日"),
            Lang::Ko => format!("{days}일"),
            Lang::En => format!("{days}d"),
        });
    }
    if hours > 0 {
        parts.push(match lang {
            Lang::ZhTw => format!("{hours}小時"),
            Lang::ZhCn => format!("{hours}小时"),
            Lang::Ja => format!("{hours}時間"),
            Lang::Ko => format!("{hours}시간"),
            Lang::En => format!("{hours}h"),
        });
    }
    if days == 0 && mins > 0 {
        parts.push(match lang {
            Lang::ZhTw | Lang::ZhCn | Lang::Ja => format!("{mins}分"),
            Lang::Ko => format!("{mins}분"),
            Lang::En => format!("{mins}m"),
        });
    }
    if parts.is_empty() {
        parts.push(t(lang, "tip.lt1m").to_string());
    }
    let sep = if matches!(lang, Lang::En | Lang::Ko) { " " } else { "" };
    let dur = parts.join(sep);
    match lang {
        Lang::ZhTw => format!("剩餘 {dur}（{local} 重置）"),
        Lang::ZhCn => format!("剩余 {dur}（{local} 重置）"),
        Lang::Ja => format!("残り {dur}（{local} リセット）"),
        Lang::Ko => format!("{dur} 남음 ({local} 초기화)"),
        Lang::En => format!("Resets in {dur} ({local})"),
    }
}
