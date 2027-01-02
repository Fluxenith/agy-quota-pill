use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};
use std::ptr::null;
use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

use crate::i18n::{self, Lang};

#[derive(Deserialize)]
struct AgyUsageResponse {
    status: Option<String>,
    command: Option<AgyCommand>,
}

#[derive(Deserialize)]
struct AgyCommand {
    data: Option<AgyUsageData>,
}

#[derive(Deserialize)]
struct AgyUsageData {
    groups: Option<Vec<AgyQuotaGroup>>,
}

#[derive(Deserialize)]
struct AgyQuotaGroup {
    name: Option<String>,
    buckets: Option<Vec<AgyQuotaBucket>>,
}

#[derive(Deserialize)]
struct AgyQuotaBucket {
    id: Option<String>,
    window: Option<String>,
    remaining_fraction: Option<f64>,
    reset_time: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResetFormat {
    DateTime,
    Countdown,
}

pub const RESET_FORMAT_CODES: &[&str] = &["datetime", "countdown"];

impl ResetFormat {
    pub fn from_str(s: &str) -> Self {
        if s.eq_ignore_ascii_case("countdown") {
            Self::Countdown
        } else {
            Self::DateTime
        }
    }
}

#[derive(Clone, Default)]
pub struct QuotaSnapshot {
    pub g5h_pct: Option<i32>,
    pub g5h_reset_unix: Option<i64>,
    pub gwk_pct: Option<i32>,
    pub gwk_reset_unix: Option<i64>,
    pub c5h_pct: Option<i32>,
    pub c5h_reset_unix: Option<i64>,
    pub cwk_pct: Option<i32>,
    pub cwk_reset_unix: Option<i64>,
    pub updated_hhmmss: Option<String>,
    pub last_error: Option<String>,
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn now_local_hhmmss() -> String {
    let mut st = SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    format!("{:02}:{:02}:{:02}", st.wHour, st.wMinute, st.wSecond)
}

pub fn now_local_timestamp() -> String {
    let mut st = SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    unsafe { GetLocalTime(&mut st) };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
    )
}

fn unix_to_local_systemtime(unix_secs: i64) -> Option<SYSTEMTIME> {
    if unix_secs < -11_644_473_600 {
        return None;
    }
    // Windows FILETIME epoch is 1601-01-01 (11644473600 seconds before 1970-01-01), in 100ns ticks.
    let ticks = (unix_secs.saturating_add(11_644_473_600) as u64).saturating_mul(10_000_000);
    let utc_ft = FILETIME {
        dwLowDateTime: (ticks & 0xFFFF_FFFF) as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc_st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local_st = utc_st;
    unsafe {
        if FileTimeToSystemTime(&utc_ft, &mut utc_st) != 0
            && SystemTimeToTzSpecificLocalTime(null(), &utc_st, &mut local_st) != 0
        {
            return Some(local_st);
        }
    }
    None
}

fn format_local_st_compact(
    local_st: &SYSTEMTIME,
    now_st: &SYSTEMTIME,
    omit_date_if_today: bool,
) -> String {
    if omit_date_if_today
        && local_st.wYear == now_st.wYear
        && local_st.wMonth == now_st.wMonth
        && local_st.wDay == now_st.wDay
    {
        format!("{:02}:{:02}", local_st.wHour, local_st.wMinute)
    } else {
        format!(
            "{:02}/{:02} {:02}:{:02}",
            local_st.wMonth, local_st.wDay, local_st.wHour, local_st.wMinute
        )
    }
}

/// Convert Unix UTC seconds to local "MM/DD HH:MM" via Win32 timezone rules.
pub fn format_unix_local_mmdd_hhmm(unix_secs: i64) -> String {
    match unix_to_local_systemtime(unix_secs) {
        Some(local_st) => format!(
            "{:02}/{:02} {:02}:{:02}",
            local_st.wMonth, local_st.wDay, local_st.wHour, local_st.wMinute
        ),
        None => "--/-- --:--".to_string(),
    }
}

/// Format reset time for compact inline pill display ("HH:MM" for same-day 5h, "MM/DD HH:MM" otherwise).
pub fn format_reset_datetime_short(reset_unix: Option<i64>, omit_date_if_today: bool) -> String {
    let Some(target) = reset_unix else {
        return String::new();
    };
    let Some(local_st) = unix_to_local_systemtime(target) else {
        return String::new();
    };
    let mut now_st: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe { GetLocalTime(&mut now_st) };
    format_local_st_compact(&local_st, &now_st, omit_date_if_today)
}

pub fn format_reset_inline(
    reset_unix: Option<i64>,
    fmt: ResetFormat,
    omit_date_if_today: bool,
) -> String {
    match fmt {
        ResetFormat::Countdown => format_countdown_short(reset_unix),
        ResetFormat::DateTime => format_reset_datetime_short(reset_unix, omit_date_if_today),
    }
}

/// Parse ISO-8601 UTC timestamp like "2026-12-27T00:25:15Z" or with fractional seconds.
pub fn parse_iso8601_utc(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.len() < 19 {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let m: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    let hh: i64 = s.get(11..13)?.parse().ok()?;
    let mm: i64 = s.get(14..16)?.parse().ok()?;
    let ss: i64 = s.get(17..19)?.parse().ok()?;

    // Gregorian calendar date to Unix days conversion
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let m_adj = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * m_adj + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;

    Some(days * 86_400 + hh * 3_600 + mm * 60 + ss)
}

pub fn format_countdown_short(reset_unix: Option<i64>) -> String {
    let Some(target) = reset_unix else {
        return String::new();
    };
    let rem = target - now_unix();
    if rem <= 0 {
        return "0m".to_string();
    }
    let total_mins = (rem + 59) / 60;
    if total_mins >= 1440 {
        let d = total_mins / 1440;
        let h = (total_mins % 1440) / 60;
        if h > 0 { format!("{d}d{h}h") } else { format!("{d}d") }
    } else if total_mins >= 60 {
        let h = total_mins / 60;
        let m = total_mins % 60;
        if m > 0 { format!("{h}h{m}m") } else { format!("{h}h") }
    } else {
        format!("{}m", total_mins.max(1))
    }
}

pub fn format_countdown_full(reset_unix: Option<i64>, lang: Lang) -> String {
    let Some(target) = reset_unix else {
        return i18n::t(lang, "tip.full").to_string();
    };
    let local = format_unix_local_mmdd_hhmm(target);
    let rem = target - now_unix();
    if rem <= 0 {
        return i18n::fmt_reset_soon(lang, &local);
    }
    let total_mins = rem / 60;
    let days = total_mins / 1440;
    let hours = (total_mins % 1440) / 60;
    let mins = total_mins % 60;
    i18n::fmt_reset_rem(lang, days, hours, mins, &local)
}

pub fn parse_usage_json(raw: &str, lang: Lang) -> Result<QuotaSnapshot, String> {
    let parsed: AgyUsageResponse =
        serde_json::from_str(raw).map_err(|_| i18n::t(lang, "err.parse").to_string())?;
    let ok = parsed
        .status
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case("SUCCESS"))
        .unwrap_or(false);
    if !ok {
        return Err(i18n::t(lang, "err.format").to_string());
    }
    let groups = parsed
        .command
        .and_then(|c| c.data)
        .and_then(|d| d.groups)
        .ok_or_else(|| i18n::t(lang, "err.format").to_string())?;

    let mut snap = QuotaSnapshot::default();
    for g in groups {
        let g_name = g.name.unwrap_or_default().to_ascii_lowercase();
        let is_gemini = g_name.contains("gemini");
        let is_3p = g_name.contains("claude") || g_name.contains("gpt") || g_name.contains("3p");

        for b in g.buckets.unwrap_or_default() {
            let Some(frac) = b.remaining_fraction else {
                continue;
            };
            let pct = (frac * 100.0).round() as i32;
            let reset = b.reset_time.as_deref().and_then(parse_iso8601_utc);
            let win = b.window.unwrap_or_default().to_ascii_lowercase();
            let bid = b.id.unwrap_or_default().to_ascii_lowercase();

            if is_gemini || bid.starts_with("gemini") {
                if win == "5h" || bid.contains("5h") {
                    snap.g5h_pct = Some(pct);
                    snap.g5h_reset_unix = reset;
                } else if win == "weekly" || bid.contains("weekly") {
                    snap.gwk_pct = Some(pct);
                    snap.gwk_reset_unix = reset;
                }
            } else if is_3p || bid.starts_with("3p") {
                if win == "5h" || bid.contains("5h") {
                    snap.c5h_pct = Some(pct);
                    snap.c5h_reset_unix = reset;
                } else if win == "weekly" || bid.contains("weekly") {
                    snap.cwk_pct = Some(pct);
                    snap.cwk_reset_unix = reset;
                }
            }
        }
    }
    snap.updated_hhmmss = Some(now_local_hhmmss());
    Ok(snap)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(year: u16, month: u16, day: u16, hour: u16, minute: u16) -> SYSTEMTIME {
        SYSTEMTIME {
            wYear: year,
            wMonth: month,
            wDayOfWeek: 0,
            wDay: day,
            wHour: hour,
            wMinute: minute,
            wSecond: 0,
            wMilliseconds: 0,
        }
    }

    #[test]
    fn compact_same_day_5h_omits_date() {
        let now = st(2027, 1, 2, 16, 49);
        let reset = st(2027, 1, 2, 21, 32);
        assert_eq!(format_local_st_compact(&reset, &now, true), "21:32");
    }

    #[test]
    fn compact_cross_day_5h_keeps_date() {
        let now = st(2027, 1, 2, 22, 15);
        let reset = st(2027, 1, 3, 2, 43);
        assert_eq!(format_local_st_compact(&reset, &now, true), "01/03 02:43");
    }

    #[test]
    fn compact_weekly_always_includes_date() {
        let now = st(2027, 1, 2, 16, 49);
        let same_day = st(2027, 1, 2, 22, 0);
        let later_week = st(2027, 1, 7, 18, 49);
        assert_eq!(format_local_st_compact(&same_day, &now, false), "01/02 22:00");
        assert_eq!(format_local_st_compact(&later_week, &now, false), "01/07 18:49");
    }

    #[test]
    fn reset_format_parsing_and_none() {
        assert_eq!(ResetFormat::from_str("datetime"), ResetFormat::DateTime);
        assert_eq!(ResetFormat::from_str("countdown"), ResetFormat::Countdown);
        assert_eq!(ResetFormat::from_str("unknown"), ResetFormat::DateTime);
        assert_eq!(format_reset_inline(None, ResetFormat::DateTime, true), "");
        assert_eq!(format_reset_inline(None, ResetFormat::Countdown, false), "");
    }
}
