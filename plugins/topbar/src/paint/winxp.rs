//! Windows XP taskbar (Luna Blue and its dark version): the bar, the flush-left green Start pill, window buttons and the tray well.

use super::*;
use winrust_common::style::winxp as xp;

/// The colours everything on the bar is drawn with in the XP styles: `let _ink = bar_scope();` at the top of a bar painter.
/// Without it a part that asks `pal()` gets the window colours, black on the blue bar.
pub(crate) fn bar_scope() -> i18n::style::PalScope {
    i18n::style::scope(winxp().then(|| xp::taskbar_pal(style())))
}

/// Hover tint for system tray cells on the cyan tray well.
pub(crate) fn tray_hover_base() -> u32 {
    if winxp() { xp::cur().tray_top } else { pal().bg }
}

/// Hover fill for system tray cells on the cyan tray well.
pub(crate) fn tray_hover_color(fallback: u32) -> u32 {
    if winxp() { mix(xp::cur().tray_top, rgb(255, 255, 255), 0.30) } else { fallback }
}

fn to_argb(c: u32, a: u8) -> u32 {
    (a as u32) << 24 | (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255)
}

unsafe fn solid_rect(dc: HDC, l: i32, t: i32, r: i32, b: i32, c: u32) {
    if r <= l || b <= t {
        return;
    }
    let old = SetDCBrushColor(dc, c);
    FillRect(dc, &RECT { left: l, top: t, right: r, bottom: b }, GetStockObject(DC_BRUSH) as HBRUSH);
    SetDCBrushColor(dc, old);
}

/// Paints the Luna Blue glossy taskbar background (horizontal or vertical).
pub(crate) unsafe fn winxp_layer(dc: HDC, cr: RECT) {
    let (w, h) = (cr.right, cr.bottom);
    let c = xp::cur();
    if vert() {
        for x in 0..w {
            solid_rect(dc, x, 0, x + 1, h, xp::taskbar_row_color(c, x, w));
        }
        let left_side = i18n::style::side() == i18n::style::Side::Left;
        let edge = if left_side { w - 1 } else { 0 };
        solid_rect(dc, edge, 0, edge + 1, h, c.taskbar_rim);
        return;
    }
    for y in 0..h {
        let src_y = if at_top() { h - 1 - y } else { y };
        solid_rect(dc, 0, y, w, y + 1, xp::taskbar_row_color(c, src_y, h));
    }
}

/// Paints the cyan Luna notification area well and its left double-groove separator.
pub(crate) unsafe fn paint_tray_well(dc: HDC, left: i32, right: i32, h: i32) {
    if right <= left || h <= 0 {
        return;
    }
    let x = xp::cur();
    let sep = sc(1).max(1);
    solid_rect(dc, left, 0, left + sep, h, x.tray_sep_dark);
    solid_rect(dc, left + sep, 0, left + sep * 2, h, x.tray_sep_light);
    let body_l = left + sep * 2;
    for y in 0..h {
        let src_y = if at_top() { h - 1 - y } else { y };
        solid_rect(dc, body_l, y, right, y + 1, xp::tray_row_color(x, src_y, h));
    }
}

/// Paints an XP Luna taskbar window button: raised blue when open, sunken deep navy when focused, orange when flashing.
pub(crate) unsafe fn paint_task_button(dc: HDC, r: RECT, active: bool, hover: f32, press: f32, attention: bool) {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 2 || h <= 2 {
        return;
    }
    let x = xp::cur();
    let px = sc(1).max(1);
    let sunken = active || press > 0.35;
    let hov = hover.clamp(0.0, 1.0);
    for y in 0..h {
        let c = xp::task_btn_row_color(x, y, h, sunken, hov, attention);
        solid_rect(dc, r.left + px, r.top + y, r.right - px, r.top + y + 1, c);
    }
    let border = if attention {
        x.task_att_border
    } else if sunken {
        x.task_act_border
    } else {
        x.task_idle_border
    };
    let top_hi = if attention {
        mix(x.task_att_top, rgb(255, 255, 255), 0.35)
    } else if sunken {
        x.task_act_border
    } else {
        mix(x.task_idle_hi, rgb(255, 255, 255), 0.18 * hov)
    };
    // Crisp bevel frame with recessed corners
    solid_rect(dc, r.left + px, r.top, r.right - px, r.top + px, border);
    solid_rect(dc, r.left + px, r.bottom - px, r.right - px, r.bottom, border);
    solid_rect(dc, r.left, r.top + px, r.left + px, r.bottom - px, border);
    solid_rect(dc, r.right - px, r.top + px, r.right, r.bottom - px, border);
    solid_rect(dc, r.left + px, r.top + px, r.right - px, r.top + px * 2, top_hi);
    if sunken && !attention {
        solid_rect(dc, r.left + px, r.top + px, r.left + px * 2, r.bottom - px, x.task_act_border);
    }
}

/// Paints the iconic flush-left full-height green XP Start pill with 4-color flag and italic bold label.
pub(crate) unsafe fn paint_start_button(dc: HDC, r: RECT, hover: f32, press: f32) {
    let c = xp::cur();
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 4 || h <= 4 {
        return;
    }
    let d = (h / 2).min(sc(14)).max(sc(6)) * 2;
    let saved = SaveDC(dc);
    let hrgn = CreateRoundRectRgn(r.left - d, r.top, r.right + 1, r.bottom + 1, d, d);
    if !hrgn.is_null() {
        ExtSelectClipRgn(dc, hrgn, RGN_AND);
        DeleteObject(hrgn);
    }
    for y_i in 0..h {
        solid_rect(dc, r.left, r.top + y_i, r.right, r.top + y_i + 1, xp::start_btn_row_color(c, y_i, h, hover, press));
    }
    RestoreDC(dc, saved);

    // Subtle dark-green outline on the right rounded edge
    let mut g: *mut GpGraphics = null_mut();
    if GdipCreateFromHDC(dc, &mut g) == 0 && !g.is_null() {
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        let mut path: *mut GpPath = null_mut();
        if GdipCreatePath(FillModeAlternate, &mut path) == 0 && !path.is_null() {
            let (x, y, wf, hf, df) = (r.left as f32, r.top as f32, w as f32, h as f32, (d as f32).min(h as f32).min(w as f32));
            GdipAddPathArc(path, x + wf - df, y, df, df, 270.0, 90.0);
            GdipAddPathArc(path, x + wf - df, y + hf - df, df, df, 0.0, 90.0);
            let mut pen: *mut GpPen = null_mut();
            if GdipCreatePen1(to_argb(c.start_border, 220), sc(1).max(1) as f32, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                windows_sys::Win32::Graphics::GdiPlus::GdipDrawPath(g, pen, path);
                GdipDeletePen(pen);
            }
            GdipDeletePath(path);
        }
        GdipDeleteGraphics(g);
    }

    // 4-color XP waving flag
    let compact = w < sc(56);
    let fsz = (h - sc(8)).clamp(sc(12), sc(20));
    let fx = if compact { r.left + (w - fsz) / 2 } else { r.left + sc(10) };
    let fy = r.top + (h - fsz) / 2;
    draw_xp_flag(dc, fx, fy, fsz);

    if compact {
        return;
    }

    let font = start_font();
    let prev = if !font.is_null() { SelectObject(dc, font) } else { null_mut() };
    let tr = RECT { left: fx + fsz + sc(6), top: r.top - sc(1), right: r.right - sc(6), bottom: r.bottom - sc(1) };
    let sh = RECT { left: tr.left + sc(1), top: tr.top + sc(1), right: tr.right + sc(1), bottom: tr.bottom + sc(1) };
    text(dc, start_label(), sh, c.start_shadow, DT_LEFT);
    text(dc, start_label(), tr, c.taskbar_ink, DT_LEFT);
    if !font.is_null() {
        SelectObject(dc, prev);
    }
}

fn start_label() -> &'static str {
    t!("пуск", "start", ja: "スタート", pt: "iniciar", zh: "开始", cs: "start", es: "inicio", de: "Start", fr: "démarrer", tr: "başlat", tw: "開始", ko: "시작", uk: "пуск", ar: "ابدأ", pl: "start")
}

/// The bold italic face of the Start label, kept until the scale or the face changes.
unsafe fn start_font() -> HFONT {
    thread_local! { static FONT: Cell<(u64, HFONT)> = const { Cell::new((0, null_mut())) }; }
    let face = i18n::style::xp_title_face();
    let px = ((if low_bar() { 15.0 } else { 17.0 } * display_scale()).round() as i32).max(1);
    let key = key_of((px, face));
    let (k, old) = FONT.get();
    if k == key && !old.is_null() { return old; }
    let font = CreateFontW(-px, 0, 0, 0, 700, 1, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr());
    if font.is_null() { return old; }
    if !old.is_null() { DeleteObject(old); }
    FONT.set((key, font));
    font
}

/// The width of the Start pill: 94 px as on Windows XP, more where the language's label needs it. Measured once per font and
/// language: layout() asks on every mouse move.
pub(crate) fn start_w() -> i32 {
    thread_local! { static WIDTH: Cell<(u64, i32)> = const { Cell::new((0, 0)) }; }
    let label = start_label();
    let key = key_of((sc(1000), i18n::style::xp_title_face(), label));
    if WIDTH.get().0 != key {
        let text_w = unsafe {
            let dc = GetDC(null_mut());
            let old = SelectObject(dc, start_font());
            let s: Vec<u16> = label.encode_utf16().collect();
            let mut size: SIZE = zeroed();
            GetTextExtentPoint32W(dc, s.as_ptr(), s.len() as i32, &mut size);
            SelectObject(dc, old);
            ReleaseDC(null_mut(), dc);
            size.cx
        };
        // the flag's place, the label, and room for the slant and the round end
        WIDTH.set((key, (sc(10 + 20 + 6) + text_w + sc(18)).max(sc(94))));
    }
    WIDTH.get().1
}

/// Draws the four-color Windows XP waving flag inside `(x, y, size, size)`.
pub(crate) unsafe fn draw_xp_flag(dc: HDC, x: i32, y: i32, size: i32) {
    let c = xp::cur();
    let s = size as f32;
    let gap = (s * 0.11).max(1.0);
    let q = (s - gap) / 2.0;
    let wave = |dx: f32| (dx / s * 2.0 - 1.0) * (s * 0.07);
    let cells = [
        (0.0, 0.0, c.flag_red),
        (q + gap, 0.0, c.flag_green),
        (0.0, q + gap, c.flag_blue),
        (q + gap, q + gap, c.flag_yellow),
    ];
    for (cx, cy, col) in cells {
        let l = (x as f32 + cx).round() as i32;
        let t = (y as f32 + cy + wave(cx + q * 0.5)).round() as i32;
        let r = (x as f32 + cx + q).round() as i32;
        let b = (y as f32 + cy + q + wave(cx + q * 0.5)).round() as i32;
        solid_rect(dc, l, t, r.max(l + 1), b.max(t + 1), col);
    }
}
