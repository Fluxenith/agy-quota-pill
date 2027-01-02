use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BLENDFUNCTION, HBITMAP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, HICON, ULW_ALPHA};

use crate::i18n::{self, Lang};
use crate::quota::{self, QuotaSnapshot};

// Minimal GDI+ flat C API bindings (gdiplus.dll ships with Windows)
#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *const c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RectF {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E200B;
const SMOOTHING_MODE_ANTI_ALIAS: i32 = 4;
const PIXEL_OFFSET_MODE_HIGH_QUALITY: i32 = 2;
const TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT: i32 = 3;
const UNIT_POINT: i32 = 3;
const UNIT_PIXEL: i32 = 2;
const FONT_STYLE_REGULAR: i32 = 0;
const FONT_STYLE_BOLD: i32 = 1;
const STRING_FORMAT_FLAGS_NO_WRAP: i32 = 0x00001000;
const STRING_FORMAT_FLAGS_MEASURE_TRAILING_SPACES: i32 = 0x00000800;
const STRING_ALIGNMENT_CENTER: i32 = 1;

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    fn GdiplusShutdown(token: usize);

    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut c_void,
    ) -> i32;
    fn GdipCreateHBITMAPFromBitmap(
        bitmap: *mut c_void,
        hbm_return: *mut HBITMAP,
        background: u32,
    ) -> i32;
    fn GdipCreateHICONFromBitmap(bitmap: *mut c_void, hbm_return: *mut HICON) -> i32;
    fn GdipDisposeImage(image: *mut c_void) -> i32;

    fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipSetSmoothingMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipGraphicsClear(graphics: *mut c_void, color: u32) -> i32;

    fn GdipCreatePath(fill_mode: i32, path: *mut *mut c_void) -> i32;
    fn GdipDeletePath(path: *mut c_void) -> i32;
    fn GdipAddPathArc(
        path: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        start_angle: f32,
        sweep_angle: f32,
    ) -> i32;
    fn GdipClosePathFigure(path: *mut c_void) -> i32;

    fn GdipCreateSolidFill(color: u32, brush: *mut *mut c_void) -> i32;
    fn GdipDeleteBrush(brush: *mut c_void) -> i32;
    fn GdipFillPath(graphics: *mut c_void, brush: *mut c_void, path: *mut c_void) -> i32;
    fn GdipFillRectangle(
        graphics: *mut c_void,
        brush: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;
    fn GdipFillEllipse(
        graphics: *mut c_void,
        brush: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;

    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut c_void) -> i32;
    fn GdipDeletePen(pen: *mut c_void) -> i32;
    fn GdipDrawPath(graphics: *mut c_void, pen: *mut c_void, path: *mut c_void) -> i32;
    fn GdipDrawEllipse(
        graphics: *mut c_void,
        pen: *mut c_void,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    ) -> i32;

    fn GdipCreateFontFamilyFromName(
        name: *const u16,
        collection: *mut c_void,
        family: *mut *mut c_void,
    ) -> i32;
    fn GdipGetGenericFontFamilySansSerif(family: *mut *mut c_void) -> i32;
    fn GdipDeleteFontFamily(family: *mut c_void) -> i32;
    fn GdipCreateFont(
        family: *const c_void,
        em_size: f32,
        style: i32,
        unit: i32,
        font: *mut *mut c_void,
    ) -> i32;
    fn GdipDeleteFont(font: *mut c_void) -> i32;

    fn GdipStringFormatGetGenericTypographic(format: *mut *mut c_void) -> i32;
    fn GdipCloneStringFormat(format: *const c_void, new_format: *mut *mut c_void) -> i32;
    fn GdipCreateStringFormat(
        attributes: i32,
        language: u16,
        format: *mut *mut c_void,
    ) -> i32;
    fn GdipDeleteStringFormat(format: *mut c_void) -> i32;
    fn GdipSetStringFormatFlags(format: *mut c_void, flags: i32) -> i32;
    fn GdipSetStringFormatAlign(format: *mut c_void, align: i32) -> i32;
    fn GdipSetStringFormatLineAlign(format: *mut c_void, align: i32) -> i32;

    fn GdipMeasureString(
        graphics: *mut c_void,
        string: *const u16,
        length: i32,
        font: *const c_void,
        layout_rect: *const RectF,
        string_format: *const c_void,
        bounding_box: *mut RectF,
        codepoints_fitted: *mut i32,
        lines_filled: *mut i32,
    ) -> i32;
    fn GdipDrawString(
        graphics: *mut c_void,
        string: *const u16,
        length: i32,
        font: *const c_void,
        layout_rect: *const RectF,
        string_format: *const c_void,
        brush: *const c_void,
    ) -> i32;
}

pub struct GdiplusGuard {
    token: usize,
}

impl GdiplusGuard {
    pub fn start() -> Self {
        let mut token = 0usize;
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: null(),
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        unsafe {
            GdiplusStartup(&mut token, &input, null_mut());
        }
        Self { token }
    }
}

impl Drop for GdiplusGuard {
    fn drop(&mut self) {
        if self.token != 0 {
            unsafe { GdiplusShutdown(self.token) };
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

fn quota_argb(pct: Option<i32>) -> u32 {
    match pct {
        None => argb(255, 154, 160, 166),
        Some(v) if v <= 15 => argb(255, 248, 113, 113),
        Some(v) if v <= 40 => argb(255, 250, 204, 21),
        Some(_) => argb(255, 74, 222, 128),
    }
}

unsafe fn create_font(family_name: &str, size: f32, style: i32, unit: i32) -> (*mut c_void, *mut c_void) {
    let wname = to_wide(family_name);
    let mut fam: *mut c_void = null_mut();
    if GdipCreateFontFamilyFromName(wname.as_ptr(), null_mut(), &mut fam) != 0 || fam.is_null() {
        GdipGetGenericFontFamilySansSerif(&mut fam);
    }
    let mut font: *mut c_void = null_mut();
    GdipCreateFont(fam, size, style, unit, &mut font);
    (fam, font)
}

unsafe fn create_rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    let mut path: *mut c_void = null_mut();
    GdipCreatePath(0, &mut path);
    let d = r * 2.0;
    GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
    GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
    GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
    GdipClosePathFigure(path);
    path
}

pub fn create_tray_icon() -> HICON {
    unsafe {
        let mut bmp: *mut c_void = null_mut();
        GdipCreateBitmapFromScan0(32, 32, 0, PIXEL_FORMAT_32BPP_PARGB, null_mut(), &mut bmp);
        let mut g: *mut c_void = null_mut();
        GdipGetImageGraphicsContext(bmp, &mut g);
        GdipSetSmoothingMode(g, SMOOTHING_MODE_ANTI_ALIAS);
        GdipSetTextRenderingHint(g, TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT);
        GdipGraphicsClear(g, 0);

        let mut bg_brush: *mut c_void = null_mut();
        GdipCreateSolidFill(argb(255, 24, 28, 36), &mut bg_brush);
        GdipFillEllipse(g, bg_brush, 2.0, 2.0, 28.0, 28.0);

        let mut pen: *mut c_void = null_mut();
        GdipCreatePen1(argb(255, 96, 165, 250), 2.5, UNIT_PIXEL, &mut pen);
        GdipDrawEllipse(g, pen, 2.0, 2.0, 28.0, 28.0);

        let (fam, font) = create_font("Segoe UI", 15.0, FONT_STYLE_BOLD, UNIT_PIXEL);
        let mut fg_brush: *mut c_void = null_mut();
        GdipCreateSolidFill(argb(255, 74, 222, 128), &mut fg_brush);

        let mut sf: *mut c_void = null_mut();
        GdipCreateStringFormat(0, 0, &mut sf);
        GdipSetStringFormatAlign(sf, STRING_ALIGNMENT_CENTER);
        GdipSetStringFormatLineAlign(sf, STRING_ALIGNMENT_CENTER);

        let wtxt = to_wide("A");
        let rect = RectF {
            x: 0.0,
            y: 1.0,
            width: 32.0,
            height: 32.0,
        };
        GdipDrawString(g, wtxt.as_ptr(), 1, font, &rect, sf, fg_brush);

        let mut hicon: HICON = null_mut();
        GdipCreateHICONFromBitmap(bmp, &mut hicon);

        GdipDeleteStringFormat(sf);
        GdipDeleteBrush(fg_brush);
        GdipDeleteFont(font);
        GdipDeleteFontFamily(fam);
        GdipDeletePen(pen);
        GdipDeleteBrush(bg_brush);
        GdipDeleteGraphics(g);
        GdipDisposeImage(bmp);

        hicon
    }
}

struct Token {
    text: String,
    font_kind: u8, // 0=badge, 1=muted, 2=week, 3=num
    color: u32,
    margin_left: f32,
    offset_y: f32,
    is_divider: bool,
}

/// Renders the translucent rounded glass pill onto the layered window and returns its new (width, height).
pub fn render_pill_window(
    hwnd: HWND,
    pos_x: i32,
    pos_y: i32,
    dpi: u32,
    scale: f64,
    opacity: f64,
    show_reset_inline: bool,
    show_weekly_reset_inline: bool,
    reset_format: quota::ResetFormat,
    lang: Lang,
    state: &QuotaSnapshot,
) -> (i32, i32) {
    let dpi_scale = (dpi.max(96) as f32) / 96.0;
    let s = (scale.clamp(0.70, 2.0) as f32) * dpi_scale;

    let g5 = state.g5h_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".to_string());
    let gw = state.gwk_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".to_string());
    let c5 = state.c5h_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".to_string());
    let cw = state.cwk_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "--%".to_string());
    let g_reset = if show_reset_inline {
        quota::format_reset_inline(state.g5h_reset_unix, reset_format, true)
    } else {
        String::new()
    };
    let gw_reset = if show_weekly_reset_inline {
        quota::format_reset_inline(state.gwk_reset_unix, reset_format, false)
    } else {
        String::new()
    };
    let c_reset = if show_reset_inline {
        quota::format_reset_inline(state.c5h_reset_unix, reset_format, true)
    } else {
        String::new()
    };
    let cw_reset = if show_weekly_reset_inline {
        quota::format_reset_inline(state.cwk_reset_unix, reset_format, false)
    } else {
        String::new()
    };
    let wk_label = i18n::t(lang, "pill.week").to_string();

    let c_muted = argb(255, 139, 148, 158);
    let c_gemini = argb(255, 96, 165, 250);
    let c_claude = argb(255, 251, 146, 60);

    let mut tokens: Vec<Token> = Vec::with_capacity(16);
    tokens.push(Token { text: "G".into(), font_kind: 0, color: c_gemini, margin_left: 0.0, offset_y: 0.0, is_divider: false });
    tokens.push(Token { text: "5h".into(), font_kind: 1, color: c_muted, margin_left: 4.0 * s, offset_y: 0.8 * s, is_divider: false });
    tokens.push(Token { text: g5, font_kind: 3, color: quota_argb(state.g5h_pct), margin_left: 3.0 * s, offset_y: 0.0, is_divider: false });
    if !g_reset.is_empty() {
        tokens.push(Token { text: format!("({g_reset})"), font_kind: 1, color: c_muted, margin_left: 3.0 * s, offset_y: 0.6 * s, is_divider: false });
    }
    tokens.push(Token { text: wk_label.clone(), font_kind: 2, color: c_muted, margin_left: 7.0 * s, offset_y: 0.5 * s, is_divider: false });
    tokens.push(Token { text: gw, font_kind: 3, color: quota_argb(state.gwk_pct), margin_left: 3.0 * s, offset_y: 0.0, is_divider: false });
    if !gw_reset.is_empty() {
        tokens.push(Token { text: format!("({gw_reset})"), font_kind: 1, color: c_muted, margin_left: 3.0 * s, offset_y: 0.6 * s, is_divider: false });
    }

    tokens.push(Token { text: String::new(), font_kind: 0, color: 0, margin_left: 8.0 * s, offset_y: 0.0, is_divider: true });

    tokens.push(Token { text: "C".into(), font_kind: 0, color: c_claude, margin_left: 8.0 * s, offset_y: 0.0, is_divider: false });
    tokens.push(Token { text: "5h".into(), font_kind: 1, color: c_muted, margin_left: 4.0 * s, offset_y: 0.8 * s, is_divider: false });
    tokens.push(Token { text: c5, font_kind: 3, color: quota_argb(state.c5h_pct), margin_left: 3.0 * s, offset_y: 0.0, is_divider: false });
    if !c_reset.is_empty() {
        tokens.push(Token { text: format!("({c_reset})"), font_kind: 1, color: c_muted, margin_left: 3.0 * s, offset_y: 0.6 * s, is_divider: false });
    }
    tokens.push(Token { text: wk_label, font_kind: 2, color: c_muted, margin_left: 7.0 * s, offset_y: 0.5 * s, is_divider: false });
    tokens.push(Token { text: cw, font_kind: 3, color: quota_argb(state.cwk_pct), margin_left: 3.0 * s, offset_y: 0.0, is_divider: false });
    if !cw_reset.is_empty() {
        tokens.push(Token { text: format!("({cw_reset})"), font_kind: 1, color: c_muted, margin_left: 3.0 * s, offset_y: 0.6 * s, is_divider: false });
    }

    unsafe {
        let (fam_badge, f_badge) = create_font("Segoe UI", 9.5 * s, FONT_STYLE_BOLD, UNIT_POINT);
        let (fam_muted, f_muted) = create_font("Segoe UI", 8.2 * s, FONT_STYLE_REGULAR, UNIT_POINT);
        let (fam_week, f_week) = create_font(i18n::weekly_font_family(lang), 8.2 * s, FONT_STYLE_REGULAR, UNIT_POINT);
        let (fam_num, f_num) = create_font("Consolas", 9.8 * s, FONT_STYLE_BOLD, UNIT_POINT);
        let fonts = [f_badge, f_muted, f_week, f_num];

        let mut base_sf: *mut c_void = null_mut();
        let mut sf: *mut c_void = null_mut();
        GdipStringFormatGetGenericTypographic(&mut base_sf);
        GdipCloneStringFormat(base_sf, &mut sf);
        GdipSetStringFormatFlags(
            sf,
            STRING_FORMAT_FLAGS_NO_WRAP | STRING_FORMAT_FLAGS_MEASURE_TRAILING_SPACES,
        );

        // Measure tokens on a 1x1 surface
        let mut m_bmp: *mut c_void = null_mut();
        let mut mg: *mut c_void = null_mut();
        GdipCreateBitmapFromScan0(1, 1, 0, PIXEL_FORMAT_32BPP_PARGB, null_mut(), &mut m_bmp);
        GdipGetImageGraphicsContext(m_bmp, &mut mg);
        GdipSetTextRenderingHint(mg, TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT);

        let mut widths = vec![0.0f32; tokens.len()];
        let mut heights = vec![0.0f32; tokens.len()];
        let mut content_w = 0.0f32;
        let mut content_h = 0.0f32;
        let zero_rect = RectF::default();

        for (i, tok) in tokens.iter().enumerate() {
            content_w += tok.margin_left;
            if tok.is_divider {
                widths[i] = (1.0 * s).max(1.0);
                heights[i] = 12.0 * s;
            } else {
                let wtxt = to_wide(&tok.text);
                let mut bbox = RectF::default();
                GdipMeasureString(
                    mg,
                    wtxt.as_ptr(),
                    (wtxt.len() - 1) as i32,
                    fonts[tok.font_kind as usize],
                    &zero_rect,
                    sf,
                    &mut bbox,
                    null_mut(),
                    null_mut(),
                );
                widths[i] = bbox.width;
                heights[i] = bbox.height;
            }
            content_w += widths[i];
            if heights[i] > content_h {
                content_h = heights[i];
            }
        }
        GdipDeleteGraphics(mg);
        GdipDisposeImage(m_bmp);

        let pad_x = 11.0 * s;
        let pad_y = 5.0 * s;
        let shadow_margin = (5.0 * s).ceil() as i32;
        let pill_w = (content_w + pad_x * 2.0).ceil() as i32;
        let pill_h = (content_h + pad_y * 2.0).ceil() as i32;
        let bmp_w = pill_w + shadow_margin * 2;
        let bmp_h = pill_h + shadow_margin * 2;

        let mut bmp: *mut c_void = null_mut();
        let mut g: *mut c_void = null_mut();
        GdipCreateBitmapFromScan0(bmp_w, bmp_h, 0, PIXEL_FORMAT_32BPP_PARGB, null_mut(), &mut bmp);
        GdipGetImageGraphicsContext(bmp, &mut g);
        GdipSetSmoothingMode(g, SMOOTHING_MODE_ANTI_ALIAS);
        GdipSetPixelOffsetMode(g, PIXEL_OFFSET_MODE_HIGH_QUALITY);
        GdipSetTextRenderingHint(g, TEXT_RENDERING_HINT_ANTI_ALIAS_GRID_FIT);
        GdipGraphicsClear(g, 0);

        let radius = ((pill_h as f32) / 2.0).min(12.0 * s);
        let px = shadow_margin as f32;
        let py = shadow_margin as f32;
        let pw = (pill_w - 1) as f32;
        let ph = (pill_h - 1) as f32;

        // Soft outer drop shadow
        for layer in (1..=3).rev() {
            let lf = layer as f32;
            let expand = lf * 1.1 * s;
            let sh_path = create_rounded_rect_path(
                px - expand * 0.5,
                py + lf * 0.6 * s,
                pw + expand,
                ph + expand * 0.6,
                radius + expand * 0.4,
            );
            let mut sh_brush: *mut c_void = null_mut();
            GdipCreateSolidFill(argb((24 / layer) as u8, 0, 0, 0), &mut sh_brush);
            GdipFillPath(g, sh_brush, sh_path);
            GdipDeleteBrush(sh_brush);
            GdipDeletePath(sh_path);
        }

        // Translucent dark glass background + crisp border
        let bg_path = create_rounded_rect_path(px, py, pw, ph, radius);
        let mut bg_brush: *mut c_void = null_mut();
        GdipCreateSolidFill(argb(234, 20, 23, 28), &mut bg_brush);
        GdipFillPath(g, bg_brush, bg_path);

        let mut border_pen: *mut c_void = null_mut();
        GdipCreatePen1(argb(58, 255, 255, 255), dpi_scale.max(1.0), UNIT_PIXEL, &mut border_pen);
        GdipDrawPath(g, border_pen, bg_path);

        GdipDeletePen(border_pen);
        GdipDeleteBrush(bg_brush);
        GdipDeletePath(bg_path);

        // Draw tokens
        let mut cur_x = px + pad_x;
        let center_y = py + (pill_h as f32) / 2.0;

        for (i, tok) in tokens.iter().enumerate() {
            cur_x += tok.margin_left;
            if tok.is_divider {
                let div_h = 12.0 * s;
                let mut div_brush: *mut c_void = null_mut();
                GdipCreateSolidFill(argb(48, 255, 255, 255), &mut div_brush);
                GdipFillRectangle(g, div_brush, cur_x, center_y - div_h / 2.0, widths[i], div_h);
                GdipDeleteBrush(div_brush);
            } else {
                let wtxt = to_wide(&tok.text);
                let rect = RectF {
                    x: cur_x,
                    y: center_y - heights[i] / 2.0 + tok.offset_y,
                    width: widths[i] + 4.0,
                    height: heights[i] + 2.0,
                };
                let mut txt_brush: *mut c_void = null_mut();
                GdipCreateSolidFill(tok.color, &mut txt_brush);
                GdipDrawString(
                    g,
                    wtxt.as_ptr(),
                    (wtxt.len() - 1) as i32,
                    fonts[tok.font_kind as usize],
                    &rect,
                    sf,
                    txt_brush,
                );
                GdipDeleteBrush(txt_brush);
            }
            cur_x += widths[i];
        }

        // Push to UpdateLayeredWindow
        let mut hbm: HBITMAP = null_mut();
        if GdipCreateHBITMAPFromBitmap(bmp, &mut hbm, 0) == 0 && !hbm.is_null() {
            let screen_dc = GetDC(null_mut());
            let mem_dc = CreateCompatibleDC(screen_dc);
            let old_obj = SelectObject(mem_dc, hbm);

            let dst = POINT { x: pos_x, y: pos_y };
            let size = SIZE { cx: bmp_w, cy: bmp_h };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: (opacity.clamp(0.45, 1.0) * 255.0).round() as u8,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };

            UpdateLayeredWindow(
                hwnd,
                screen_dc,
                &dst,
                &size,
                mem_dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            );

            SelectObject(mem_dc, old_obj);
            DeleteDC(mem_dc);
            ReleaseDC(null_mut(), screen_dc);
            DeleteObject(hbm);
        }

        GdipDeleteGraphics(g);
        GdipDisposeImage(bmp);
        GdipDeleteStringFormat(sf);
        GdipDeleteFont(f_badge);
        GdipDeleteFont(f_muted);
        GdipDeleteFont(f_week);
        GdipDeleteFont(f_num);
        GdipDeleteFontFamily(fam_badge);
        GdipDeleteFontFamily(fam_muted);
        GdipDeleteFontFamily(fam_week);
        GdipDeleteFontFamily(fam_num);

        (bmp_w, bmp_h)
    }
}
