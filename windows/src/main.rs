#![windows_subsystem = "windows"]

mod gdip;
mod i18n;
mod quota;

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, TOOLTIPS_CLASSW,
    TTDT_AUTOPOP, TTDT_INITIAL, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_SETDELAYTIME,
    TTM_SETMAXTIPWIDTH, TTM_UPDATETIPTEXTW, TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW,
};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, GetWindowRect,
    LoadCursorW, MessageBoxW, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterWindowMessageW, SendMessageW, SetForegroundWindow, SetProcessDPIAware, SetTimer,
    SetWindowPos, ShowWindow, SystemParametersInfoW, TrackPopupMenuEx, TranslateMessage,
    HICON, HWND_NOTOPMOST, HWND_TOPMOST, IDC_SIZEALL, MB_ICONERROR, MB_OK, MF_CHECKED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MSG, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_HIDE, SW_SHOWNOACTIVATE, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_APP, WM_CONTEXTMENU, WM_DESTROY, WM_DPICHANGED, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_NULL, WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use i18n::Lang;
use quota::QuotaSnapshot;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const WM_APP_TRAY: u32 = WM_APP + 1;
const WM_APP_POLL_DONE: u32 = WM_APP + 2;
const TIMER_POLL: usize = 1;
const TIMER_UI: usize = 2;

// Menu command IDs
const CMD_REFRESH: u32 = 1001;
const CMD_TOGGLE_RESET: u32 = 1002;
const CMD_TOGGLE_WEEKLY_RESET: u32 = 1008;
const CMD_TOGGLE_TOPMOST: u32 = 1003;
const CMD_RESET_POS: u32 = 1004;
const CMD_TOGGLE_AUTOSTART: u32 = 1005;
const CMD_TOGGLE_VIS: u32 = 1006;
const CMD_EXIT: u32 = 1007;
const CMD_OPACITY_BASE: u32 = 1100; // 1100..1103
const CMD_LANG_BASE: u32 = 1200; // 1200..1205
const CMD_SCALE_BASE: u32 = 1300; // 1300..1306
const CMD_RESET_FMT_BASE: u32 = 1400; // 1400..1401

const OPACITIES: &[f64] = &[1.0, 0.92, 0.80, 0.65];
const SCALES: &[f64] = &[0.75, 0.85, 1.0, 1.15, 1.30, 1.50, 1.80];

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AppConfig {
    left: Option<i32>,
    top: Option<i32>,
    #[serde(default = "default_scale")]
    scale: f64,
    #[serde(default = "default_opacity")]
    opacity: f64,
    #[serde(default = "default_true")]
    topmost: bool,
    #[serde(default = "default_true")]
    show_reset_inline: bool,
    #[serde(default = "default_true")]
    show_weekly_reset_inline: bool,
    #[serde(default = "default_reset_format")]
    reset_format: String,
    #[serde(default = "default_poll")]
    poll_seconds: u32,
    #[serde(default = "default_lang")]
    language: String,
}

fn default_scale() -> f64 { 1.0 }
fn default_opacity() -> f64 { 0.92 }
fn default_true() -> bool { true }
fn default_reset_format() -> String { "datetime".to_string() }
fn default_poll() -> u32 { 60 }
fn default_lang() -> String { "auto".to_string() }

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            left: None,
            top: None,
            scale: default_scale(),
            opacity: default_opacity(),
            topmost: true,
            show_reset_inline: true,
            show_weekly_reset_inline: true,
            reset_format: default_reset_format(),
            poll_seconds: 60,
            language: default_lang(),
        }
    }
}

static POLLING_ACTIVE: AtomicBool = AtomicBool::new(false);
static PENDING_POLL: Mutex<Option<Result<QuotaSnapshot, String>>> = Mutex::new(None);
static TASKBAR_CREATED_MSG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

struct AppState {
    hwnd: HWND,
    tooltip_hwnd: HWND,
    tray_icon: HICON,
    agy_path: PathBuf,
    exe_path: PathBuf,
    config_path: PathBuf,
    log_path: PathBuf,
    config: AppConfig,
    quota: QuotaSnapshot,
    pos_x: i32,
    pos_y: i32,
    width: i32,
    height: i32,
    visible: bool,
    auto_positioned: bool,
    first_data_logged: bool,
    is_dragging: bool,
    drag_start_cursor: POINT,
    drag_start_win: POINT,
}

thread_local! {
    static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn resolve_writable_path(base_dir: &PathBuf, file_name: &str) -> PathBuf {
    let candidate = base_dir.join(file_name);
    let probe = base_dir.join(format!(".write-probe-{}", std::process::id()));
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        return candidate;
    }
    let appdata = env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| base_dir.clone())
        .join("AgyQuotaPill");
    let _ = fs::create_dir_all(&appdata);
    appdata.join(file_name)
}

fn resolve_agy_path() -> Option<PathBuf> {
    if let Ok(path_env) = env::var("PATH") {
        for dir in path_env.split(';') {
            let p = PathBuf::from(dir.trim()).join("agy.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let mut fallbacks = Vec::new();
    if let Ok(local) = env::var("LOCALAPPDATA") {
        fallbacks.push(PathBuf::from(&local).join(r"agy\bin\agy.exe"));
        fallbacks.push(PathBuf::from(&local).join(r"Programs\Antigravity\agy.exe"));
    }
    if let Ok(profile) = env::var("USERPROFILE") {
        fallbacks.push(PathBuf::from(profile).join(r".local\bin\agy.exe"));
    }
    fallbacks.into_iter().find(|p| p.is_file())
}

fn write_log(path: &PathBuf, msg: &str) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "[{}] {msg}", quota::now_local_timestamp());
    }
}

fn load_config(path: &PathBuf) -> AppConfig {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<AppConfig>(&s).ok())
        .map(|mut c| {
            c.scale = c.scale.clamp(0.70, 2.0);
            c.opacity = c.opacity.clamp(0.45, 1.0);
            c.poll_seconds = c.poll_seconds.max(30);
            c
        })
        .unwrap_or_default()
}

fn save_config(path: &PathBuf, cfg: &AppConfig) {
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}

// Registry HKCU\...\Run autostart management
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE_NAME: &str = "AgyQuotaPill";

fn is_autostart_enabled() -> bool {
    let sub = to_wide(RUN_SUBKEY);
    let val = to_wide(RUN_VALUE_NAME);
    let mut hkey: HKEY = null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let mut size = 0u32;
        let exists = RegQueryValueExW(hkey, val.as_ptr(), null_mut(), null_mut(), null_mut(), &mut size) == 0;
        RegCloseKey(hkey);
        exists
    }
}

fn set_autostart(enable: bool, exe_path: &PathBuf) {
    // Clean up any legacy Startup folder shortcut so we never launch twice
    if let Ok(appdata) = env::var("APPDATA") {
        let startup = PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        for old in ["AgyQuotaPill.lnk", "AntigravityQuotaPill.lnk"] {
            let p = startup.join(old);
            if p.exists() {
                let _ = fs::remove_file(p);
            }
        }
    }

    let sub = to_wide(RUN_SUBKEY);
    let val = to_wide(RUN_VALUE_NAME);
    let mut hkey: HKEY = null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) != 0 {
            return;
        }
        if enable {
            let cmd = format!("\"{}\"", exe_path.display());
            let wcmd = to_wide(&cmd);
            let byte_len = (wcmd.len() * 2) as u32;
            RegSetValueExW(
                hkey,
                val.as_ptr(),
                0,
                REG_SZ,
                wcmd.as_ptr() as *const u8,
                byte_len,
            );
        } else {
            RegDeleteValueW(hkey, val.as_ptr());
        }
        RegCloseKey(hkey);
    }
}

impl AppState {
    fn lang(&self) -> Lang {
        i18n::resolve_lang(&self.config.language)
    }

    fn reset_format(&self) -> quota::ResetFormat {
        quota::ResetFormat::from_str(&self.config.reset_format)
    }

    fn enforce_topmost(&self) {
        let z = if self.config.topmost {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            SetWindowPos(
                self.hwnd,
                z,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    fn default_position(&self) -> (i32, i32) {
        let mut area = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        unsafe {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as *mut _, 0);
        }
        let w = if self.width > 0 { self.width } else { 290 };
        let h = if self.height > 0 { self.height } else { 36 };
        (area.right - w - 12, area.bottom - h - 8)
    }

    fn clamp_to_screens(&mut self) {
        unsafe {
            let vl = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vt = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if self.pos_x < vl - 20
                || self.pos_x > vl + vw - 40
                || self.pos_y < vt - 20
                || self.pos_y > vt + vh - 20
            {
                let (x, y) = self.default_position();
                self.pos_x = x;
                self.pos_y = y;
                self.config.left = Some(x);
                self.config.top = Some(y);
                save_config(&self.config_path, &self.config);
            }
        }
    }

    fn place_default_position(&mut self) {
        let (x, y) = self.default_position();
        self.pos_x = x;
        self.pos_y = y;
        self.config.left = Some(x);
        self.config.top = Some(y);
        save_config(&self.config_path, &self.config);
        self.render();
    }

    fn build_tooltip_text(&self) -> String {
        let lang = self.lang();
        let g5 = self.quota.g5h_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
        let gw = self.quota.gwk_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
        let c5 = self.quota.c5h_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
        let cw = self.quota.cwk_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());

        let mut lines = vec![
            i18n::t(lang, "tip.title").to_string(),
            "──────────────────────".to_string(),
            format!("{}: {}  {}", i18n::t(lang, "tip.g5h"), g5, quota::format_countdown_full(self.quota.g5h_reset_unix, lang)),
            format!("{}: {}  {}", i18n::t(lang, "tip.gwk"), gw, quota::format_countdown_full(self.quota.gwk_reset_unix, lang)),
            format!("{}: {}  {}", i18n::t(lang, "tip.c5h"), c5, quota::format_countdown_full(self.quota.c5h_reset_unix, lang)),
            format!("{}: {}  {}", i18n::t(lang, "tip.cwk"), cw, quota::format_countdown_full(self.quota.cwk_reset_unix, lang)),
            "──────────────────────".to_string(),
        ];
        if let Some(ref err) = self.quota.last_error {
            lines.push(i18n::fmt_status(lang, err));
        } else if let Some(ref ts) = self.quota.updated_hhmmss {
            lines.push(i18n::fmt_updated(lang, ts, self.config.poll_seconds));
        } else {
            lines.push(i18n::t(lang, "tip.loading").to_string());
        }
        lines.push(i18n::t(lang, "tip.hint").to_string());
        lines.join("\r\n")
    }

    fn render(&mut self) {
        let dpi = unsafe { GetDpiForWindow(self.hwnd) };
        let (w, h) = gdip::render_pill_window(
            self.hwnd,
            self.pos_x,
            self.pos_y,
            dpi,
            self.config.scale,
            self.config.opacity,
            self.config.show_reset_inline,
            self.config.show_weekly_reset_inline,
            self.reset_format(),
            self.lang(),
            &self.quota,
        );
        self.width = w;
        self.height = h;
        self.update_tooltip();
        self.update_tray(NIM_MODIFY);
    }

    fn update_tooltip(&self) {
        if self.tooltip_hwnd.is_null() {
            return;
        }
        let mut wtip = to_wide(&self.build_tooltip_text());
        let mut ti: TTTOOLINFOW = unsafe { std::mem::zeroed() };
        ti.cbSize = std::mem::size_of::<TTTOOLINFOW>() as u32;
        ti.uFlags = TTF_IDISHWND | TTF_SUBCLASS;
        ti.hwnd = self.hwnd;
        ti.uId = self.hwnd as usize;
        ti.lpszText = wtip.as_mut_ptr();
        unsafe {
            SendMessageW(self.tooltip_hwnd, TTM_UPDATETIPTEXTW, 0, &ti as *const _ as LPARAM);
        }
    }

    fn update_tray(&self, action: u32) {
        let g5 = self.quota.g5h_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
        let gw = self.quota.gwk_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
        let c5 = self.quota.c5h_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
        let cw = self.quota.cwk_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".into());
        let tip = format!("AGY G:{g5}/{gw} C:{c5}/{cw}");

        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_APP_TRAY;
        nid.hIcon = self.tray_icon;

        for (dst, src) in nid.szTip.iter_mut().zip(tip.encode_utf16().take(127)) {
            *dst = src;
        }
        unsafe {
            Shell_NotifyIconW(action, &nid);
        }
    }

    fn trigger_poll(&self) {
        if POLLING_ACTIVE.swap(true, Ordering::SeqCst) {
            return;
        }
        let hwnd_raw = self.hwnd as usize;
        let agy = self.agy_path.clone();
        let log_path = self.log_path.clone();
        let lang = self.lang();

        std::thread::spawn(move || {
            let outcome = match Command::new(&agy)
                .args(["usage", "--json"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            {
                Ok(out) => {
                    let code = out.status.code().unwrap_or(-1);
                    if out.status.success() {
                        let stdout = String::from_utf8_lossy(&out.stdout);
                        quota::parse_usage_json(&stdout, lang)
                    } else {
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        write_log(&log_path, &format!("agy exit={code} err={}", stderr.trim()));
                        Err(i18n::fmt_exit_err(lang, code))
                    }
                }
                Err(e) => {
                    write_log(&log_path, &format!("poll spawn error: {e}"));
                    Err(i18n::t(lang, "err.start").to_string())
                }
            };

            if let Ok(mut guard) = PENDING_POLL.lock() {
                *guard = Some(outcome);
            }
            POLLING_ACTIVE.store(false, Ordering::SeqCst);
            unsafe {
                PostMessageW(hwnd_raw as HWND, WM_APP_POLL_DONE, 0, 0);
            }
        });
    }

    fn build_context_menu(&self) -> *mut std::ffi::c_void {
        let lang = self.lang();
        unsafe {
            let hmenu = CreatePopupMenu();
            let hreset_fmt = CreatePopupMenu();
            let hscale = CreatePopupMenu();
            let hopacity = CreatePopupMenu();
            let hlang = CreatePopupMenu();

            let active_fmt = self.reset_format();
            for (idx, &code) in quota::RESET_FORMAT_CODES.iter().enumerate() {
                let key = if code == "countdown" {
                    "menu.resetFormat.countdown"
                } else {
                    "menu.resetFormat.datetime"
                };
                let lbl = to_wide(i18n::t(lang, key));
                let is_cur = quota::ResetFormat::from_str(code) == active_fmt;
                let flags = MF_STRING | if is_cur { MF_CHECKED } else { 0 };
                AppendMenuW(
                    hreset_fmt,
                    flags,
                    (CMD_RESET_FMT_BASE + idx as u32) as usize,
                    lbl.as_ptr(),
                );
            }

            for (idx, &sc) in SCALES.iter().enumerate() {
                let lbl = to_wide(&format!("{}%", (sc * 100.0).round() as i32));
                let flags = MF_STRING | if (self.config.scale - sc).abs() < 0.03 { MF_CHECKED } else { 0 };
                AppendMenuW(hscale, flags, (CMD_SCALE_BASE + idx as u32) as usize, lbl.as_ptr());
            }

            for (idx, &op) in OPACITIES.iter().enumerate() {
                let lbl = to_wide(&format!("{}%", (op * 100.0).round() as i32));
                let flags = MF_STRING | if (self.config.opacity - op).abs() < 0.02 { MF_CHECKED } else { 0 };
                AppendMenuW(hopacity, flags, (CMD_OPACITY_BASE + idx as u32) as usize, lbl.as_ptr());
            }

            for (idx, &code) in i18n::SUPPORTED_CODES.iter().enumerate() {
                let lbl = to_wide(i18n::lang_display_name(code, lang));
                let flags = MF_STRING | if self.config.language.eq_ignore_ascii_case(code) { MF_CHECKED } else { 0 };
                AppendMenuW(hlang, flags, (CMD_LANG_BASE + idx as u32) as usize, lbl.as_ptr());
            }

            let add = |id: u32, key: &str, checked: bool| {
                let lbl = to_wide(i18n::t(lang, key));
                let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
                AppendMenuW(hmenu, flags, id as usize, lbl.as_ptr());
            };

            add(CMD_REFRESH, "menu.refresh", false);
            AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
            add(CMD_TOGGLE_RESET, "menu.resetInline", self.config.show_reset_inline);
            add(CMD_TOGGLE_WEEKLY_RESET, "menu.weeklyResetInline", self.config.show_weekly_reset_inline);

            let rf_lbl = to_wide(i18n::t(lang, "menu.resetFormat"));
            AppendMenuW(hmenu, MF_POPUP, hreset_fmt as usize, rf_lbl.as_ptr());

            add(CMD_TOGGLE_TOPMOST, "menu.topmost", self.config.topmost);

            let sz_lbl = to_wide(i18n::t(lang, "menu.size"));
            AppendMenuW(hmenu, MF_POPUP, hscale as usize, sz_lbl.as_ptr());

            let op_lbl = to_wide(i18n::t(lang, "menu.opacity"));
            AppendMenuW(hmenu, MF_POPUP, hopacity as usize, op_lbl.as_ptr());

            let lg_lbl = to_wide(i18n::t(lang, "menu.language"));
            AppendMenuW(hmenu, MF_POPUP, hlang as usize, lg_lbl.as_ptr());

            add(CMD_RESET_POS, "menu.resetPos", false);
            add(CMD_TOGGLE_AUTOSTART, "menu.autostart", is_autostart_enabled());
            AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
            add(CMD_TOGGLE_VIS, "menu.toggle", false);
            add(CMD_EXIT, "menu.exit", false);

            hmenu
        }
    }

    /// Returns true if the caller should destroy the window (after dropping APP borrow).
    fn handle_menu_cmd(&mut self, cmd: u32) -> bool {
        if cmd == 0 {
            return false;
        }
        if cmd == CMD_REFRESH {
            self.trigger_poll();
        } else if cmd == CMD_TOGGLE_RESET {
            self.config.show_reset_inline = !self.config.show_reset_inline;
            save_config(&self.config_path, &self.config);
            self.render();
            if self.auto_positioned {
                self.place_default_position();
            }
        } else if cmd == CMD_TOGGLE_WEEKLY_RESET {
            self.config.show_weekly_reset_inline = !self.config.show_weekly_reset_inline;
            save_config(&self.config_path, &self.config);
            self.render();
            if self.auto_positioned {
                self.place_default_position();
            }
        } else if cmd == CMD_TOGGLE_TOPMOST {
            self.config.topmost = !self.config.topmost;
            save_config(&self.config_path, &self.config);
            self.enforce_topmost();
        } else if cmd == CMD_RESET_POS {
            self.visible = true;
            unsafe { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE) };
            self.auto_positioned = true;
            self.place_default_position();
            self.enforce_topmost();
        } else if cmd == CMD_TOGGLE_AUTOSTART {
            set_autostart(!is_autostart_enabled(), &self.exe_path);
        } else if cmd == CMD_TOGGLE_VIS {
            self.toggle_visibility();
        } else if cmd == CMD_EXIT {
            return true;
        } else if (CMD_SCALE_BASE..CMD_SCALE_BASE + SCALES.len() as u32).contains(&cmd) {
            let idx = (cmd - CMD_SCALE_BASE) as usize;
            self.config.scale = SCALES[idx];
            save_config(&self.config_path, &self.config);
            self.render();
            if self.auto_positioned {
                self.place_default_position();
            }
        } else if (CMD_OPACITY_BASE..CMD_OPACITY_BASE + OPACITIES.len() as u32).contains(&cmd) {
            let idx = (cmd - CMD_OPACITY_BASE) as usize;
            self.config.opacity = OPACITIES[idx];
            save_config(&self.config_path, &self.config);
            self.render();
        } else if (CMD_RESET_FMT_BASE
            ..CMD_RESET_FMT_BASE + quota::RESET_FORMAT_CODES.len() as u32)
            .contains(&cmd)
        {
            let idx = (cmd - CMD_RESET_FMT_BASE) as usize;
            self.config.reset_format = quota::RESET_FORMAT_CODES[idx].to_string();
            save_config(&self.config_path, &self.config);
            self.render();
            if self.auto_positioned {
                self.place_default_position();
            }
        } else if (CMD_LANG_BASE..CMD_LANG_BASE + i18n::SUPPORTED_CODES.len() as u32).contains(&cmd) {
            let idx = (cmd - CMD_LANG_BASE) as usize;
            self.config.language = i18n::SUPPORTED_CODES[idx].to_string();
            save_config(&self.config_path, &self.config);
            self.render();
            if self.auto_positioned {
                self.place_default_position();
            }
        }
        false
    }

    fn toggle_visibility(&mut self) {
        self.visible = !self.visible;
        unsafe {
            if self.visible {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                self.render();
                self.enforce_topmost();
            } else {
                ShowWindow(self.hwnd, SW_HIDE);
            }
        }
    }
}

/// Runs the modal popup menu WITHOUT holding an active RefCell borrow on APP.
unsafe fn show_popup_menu_safely(hwnd: HWND) {
    let hmenu = APP.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|opt| opt.as_ref().map(|app| app.build_context_menu()))
    });
    let Some(hmenu) = hmenu else {
        return;
    };

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenuEx(
        hmenu,
        TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON | TPM_RETURNCMD,
        pt.x,
        pt.y,
        hwnd,
        null(),
    ) as u32;
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(hmenu);

    if cmd != 0 {
        let should_destroy = APP.with(|cell| {
            cell.try_borrow_mut()
                .ok()
                .and_then(|mut opt| opt.as_mut().map(|app| app.handle_menu_cmd(cmd)))
                .unwrap_or(false)
        });
        if should_destroy {
            DestroyWindow(hwnd);
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Fast-path: never touch APP for unhandled synchronous messages (WM_WINDOWPOS*, WM_SIZE, etc.)
    let tb_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
    let is_tb_created = tb_msg != 0 && msg == tb_msg;
    let is_handled_msg = is_tb_created
        || matches!(
            msg,
            WM_APP_POLL_DONE
                | WM_TIMER
                | WM_LBUTTONDOWN
                | WM_MOUSEMOVE
                | WM_LBUTTONUP
                | WM_RBUTTONUP
                | WM_MOUSEWHEEL
                | WM_DPICHANGED
                | WM_APP_TRAY
                | WM_DESTROY
        );
    if !is_handled_msg {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    // Modal popup menus run a nested message loop, so never hold an APP borrow across them.
    if msg == WM_RBUTTONUP {
        show_popup_menu_safely(hwnd);
        return 0;
    }
    if msg == WM_APP_TRAY {
        let ev = (lparam as u32) & 0xFFFF;
        if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
            show_popup_menu_safely(hwnd);
            return 0;
        }
    }

    let handled = APP.with(|cell| {
        let Ok(mut opt) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(app) = opt.as_mut() else {
            return false;
        };

        if is_tb_created {
            app.update_tray(NIM_ADD);
            return true;
        }

        match msg {
            WM_APP_POLL_DONE => {
                let res = PENDING_POLL.lock().ok().and_then(|mut g| g.take());
                if let Some(outcome) = res {
                    match outcome {
                        Ok(snap) => {
                            app.quota = snap;
                            if !app.first_data_logged {
                                app.first_data_logged = true;
                                write_log(
                                    &app.log_path,
                                    &format!(
                                        "Loaded quota: G5h={}% GWk={}% C5h={}% CWk={}%",
                                        app.quota.g5h_pct.unwrap_or(-1),
                                        app.quota.gwk_pct.unwrap_or(-1),
                                        app.quota.c5h_pct.unwrap_or(-1),
                                        app.quota.cwk_pct.unwrap_or(-1),
                                    ),
                                );
                            }
                        }
                        Err(e) => {
                            app.quota.last_error = Some(e);
                        }
                    }
                    app.render();
                    if app.auto_positioned {
                        app.place_default_position();
                    }
                }
                true
            }
            WM_TIMER => {
                if wparam == TIMER_POLL {
                    app.trigger_poll();
                    if app.config.topmost && app.visible {
                        app.enforce_topmost();
                    }
                } else if wparam == TIMER_UI {
                    app.render();
                }
                true
            }
            WM_LBUTTONDOWN => {
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetWindowRect(hwnd, &mut rc);
                app.is_dragging = true;
                app.drag_start_cursor = pt;
                app.drag_start_win = POINT { x: rc.left, y: rc.top };
                SetCapture(hwnd);
                true
            }
            WM_MOUSEMOVE => {
                if app.is_dragging {
                    let mut pt = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut pt);
                    let nx = app.drag_start_win.x + (pt.x - app.drag_start_cursor.x);
                    let ny = app.drag_start_win.y + (pt.y - app.drag_start_cursor.y);
                    app.pos_x = nx;
                    app.pos_y = ny;
                    SetWindowPos(
                        hwnd,
                        null_mut(),
                        nx,
                        ny,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                true
            }
            WM_LBUTTONUP => {
                if app.is_dragging {
                    app.is_dragging = false;
                    ReleaseCapture();
                    app.auto_positioned = false;
                    app.config.left = Some(app.pos_x);
                    app.config.top = Some(app.pos_y);
                    save_config(&app.config_path, &app.config);
                }
                true
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam >> 16) as u16) as i16;
                let step = if delta > 0 { 0.08 } else { -0.08 };
                app.config.scale = ((app.config.scale + step).clamp(0.70, 2.0) * 100.0).round() / 100.0;
                save_config(&app.config_path, &app.config);
                app.render();
                if app.auto_positioned {
                    app.place_default_position();
                }
                true
            }
            WM_DPICHANGED => {
                app.render();
                true
            }
            WM_APP_TRAY => {
                let ev = (lparam as u32) & 0xFFFF;
                if ev == WM_LBUTTONUP {
                    app.toggle_visibility();
                }
                true
            }
            WM_DESTROY => {
                app.update_tray(NIM_DELETE);
                if !app.tray_icon.is_null() {
                    DestroyIcon(app.tray_icon);
                    app.tray_icon = null_mut();
                }
                PostQuitMessage(0);
                true
            }
            _ => false,
        }
    });

    if handled {
        0
    } else {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

fn main() {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            SetProcessDPIAware();
        }
    }

    // Single-instance Mutex
    let mname = to_wide(r"Local\AntigravityQuotaPillSingleInstance");
    let mutex = unsafe { CreateMutexW(null(), 1, mname.as_ptr()) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if !mutex.is_null() {
            unsafe { CloseHandle(mutex) };
        }
        return;
    }

    let Some(agy_path) = resolve_agy_path() else {
        let lang = i18n::detect_system_lang();
        let body = to_wide(i18n::t(lang, "err.noAgy"));
        let title = to_wide("Antigravity Quota Pill");
        unsafe { MessageBoxW(null_mut(), body.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR) };
        if !mutex.is_null() {
            unsafe { CloseHandle(mutex) };
        }
        return;
    };

    let _gdip = gdip::GdiplusGuard::start();

    let exe_path = env::current_exe().unwrap_or_else(|_| PathBuf::from("AgyQuotaPill.exe"));
    let base_dir = exe_path
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let config_path = resolve_writable_path(&base_dir, "config.json");
    let log_path = resolve_writable_path(&base_dir, "pill.log");
    let config = load_config(&config_path);

    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_WIN95_CLASSES,
        };
        InitCommonControlsEx(&icc);

        let hinst = GetModuleHandleW(null());
        let cls_name = to_wide("AgyQuotaPillLayeredWnd");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_SIZEALL),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: cls_name.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc);

        let title = to_wide("Antigravity Quota Pill");
        let ex_style = WS_EX_LAYERED
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE
            | if config.topmost { WS_EX_TOPMOST } else { 0 };

        let hwnd = CreateWindowExW(
            ex_style,
            cls_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        if hwnd.is_null() {
            return;
        }

        // Native hover tooltip
        let tooltip_hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            TOOLTIPS_CLASSW,
            null(),
            WS_POPUP | TTS_NOPREFIX | TTS_ALWAYSTIP,
            0,
            0,
            0,
            0,
            hwnd,
            null_mut(),
            hinst,
            null(),
        );
        if !tooltip_hwnd.is_null() {
            SendMessageW(tooltip_hwnd, TTM_SETMAXTIPWIDTH, 0, 460);
            SendMessageW(tooltip_hwnd, TTM_SETDELAYTIME, TTDT_AUTOPOP as WPARAM, 15000);
            SendMessageW(tooltip_hwnd, TTM_SETDELAYTIME, TTDT_INITIAL as WPARAM, 250);
            let mut empty = to_wide("");
            let mut ti: TTTOOLINFOW = std::mem::zeroed();
            ti.cbSize = std::mem::size_of::<TTTOOLINFOW>() as u32;
            ti.uFlags = TTF_IDISHWND | TTF_SUBCLASS;
            ti.hwnd = hwnd;
            ti.uId = hwnd as usize;
            ti.lpszText = empty.as_mut_ptr();
            SendMessageW(tooltip_hwnd, TTM_ADDTOOLW, 0, &ti as *const _ as LPARAM);
        }

        let tray_icon = gdip::create_tray_icon();
        let tb_msg_name = to_wide("TaskbarCreated");
        let taskbar_created_msg = RegisterWindowMessageW(tb_msg_name.as_ptr());
        TASKBAR_CREATED_MSG.store(taskbar_created_msg, Ordering::Relaxed);

        let has_saved = config.left.is_some() && config.top.is_some();
        let poll_ms = config.poll_seconds.max(30) * 1000;

        let mut app = AppState {
            hwnd,
            tooltip_hwnd,
            tray_icon,
            agy_path: agy_path.clone(),
            exe_path,
            config_path,
            log_path: log_path.clone(),
            pos_x: config.left.unwrap_or(0),
            pos_y: config.top.unwrap_or(0),
            config,
            quota: QuotaSnapshot::default(),
            width: 0,
            height: 0,
            visible: true,
            auto_positioned: !has_saved,
            first_data_logged: false,
            is_dragging: false,
            drag_start_cursor: POINT { x: 0, y: 0 },
            drag_start_win: POINT { x: 0, y: 0 },
        };

        app.update_tray(NIM_ADD);
        app.render();
        if has_saved {
            app.clamp_to_screens();
            app.render();
        } else {
            app.place_default_position();
        }
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        app.enforce_topmost();

        SetTimer(hwnd, TIMER_POLL, poll_ms, None);
        SetTimer(hwnd, TIMER_UI, 30_000, None);

        write_log(&log_path, &format!("Started Rust pill with agy={}", agy_path.display()));
        app.trigger_poll();

        APP.with(|cell| {
            *cell.borrow_mut() = Some(app);
        });

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        APP.with(|cell| {
            *cell.borrow_mut() = None;
        });

        if !mutex.is_null() {
            CloseHandle(mutex);
        }
    }
}
