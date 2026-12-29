//! What Windows 98, XP, and 7 add on top of a flat fill: 3D bevels, Luna buttons, etched lines, or Aero glass. Win7 Dark stays flat.
use super::{Style, mix, pal, palette::scoped, rgb, style, winxp};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::{Gdi::*, GdiPlus::*};

fn to_argb(c: u32, a: u8) -> u32 {
    (a as u32) << 24 | (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255)
}

/// A face the Luna finish belongs on: cream, grey or a pale tint. Selections, accent fills and the red buttons stay plain.
fn neutral(c: u32) -> bool {
    let ch = [c & 255, c >> 8 & 255, c >> 16 & 255];
    ch.iter().max().unwrap() - ch.iter().min().unwrap() < 90
}

unsafe fn xp_control_finish(dc: HDC, r: RECT, c: u32, rad: i32, px: i32) {
    let RECT { left: l, top: t, right, bottom: b } = r;
    let (w, h) = (right - l, b - t);
    let x = winxp::cur();
    if rad <= 0 {
        // the light twin of an etched line; on the dark faces a white one would glare
        let twin = if style().light() { rgb(255, 255, 255) } else { mix(pal().bg, 0, 0.35) };
        if c == pal().line && h <= 2 * px && w > 8 * px {
            unsafe { solid(dc, l, b, right, b + px, twin) };
        } else if c == pal().line && w <= 2 * px && h > 8 * px {
            unsafe { solid(dc, right, t, right + px, b, twin) };
        }
        return;
    }
    if w < 12 * px || h < 12 * px || h > 64 * px || rad >= w.min(h) || !neutral(c) {
        return;
    }
    unsafe {
        let mut g: *mut GpGraphics = std::ptr::null_mut();
        if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
            return;
        }
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        // the outline `inset` px inside the fill, with the fill's own corners: anything else leaves its corners outside the shape
        let outline = |inset: f32| {
            let square = style().square();
            let (wf, hf) = (w as f32 - 2.0 * inset, h as f32 - 2.0 * inset);
            let d = (rad as f32 - 2.0 * inset).max(1.0).min(wf).min(hf);
            let (x, y) = (l as f32 + inset, t as f32 + inset);
            let mut path: *mut GpPath = std::ptr::null_mut();
            if GdipCreatePath(FillModeAlternate, &mut path) != 0 || path.is_null() {
                return std::ptr::null_mut();
            }
            if square {
                GdipAddPathRectangle(path, x, y, wf, hf);
                return path;
            }
            GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
            GdipAddPathArc(path, x + wf - d, y, d, d, 270.0, 90.0);
            GdipAddPathArc(path, x + wf - d, y + hf - d, d, d, 0.0, 90.0);
            GdipAddPathArc(path, x, y + hf - d, d, d, 90.0, 90.0);
            GdipClosePathFigure(path);
            path
        };
        let half = px as f32 / 2.0;
        let rim = outline(half);
        let inner = outline(px as f32);
        if !inner.is_null() {
            // over the face inside the border, one tint of the upper or lower rows at a time, cut to the rounded shape
            let tint = |top: i32, bottom: i32, argb: u32| {
                let mut br: *mut GpSolidFill = std::ptr::null_mut();
                if bottom > top && GdipCreateSolidFill(argb, &mut br) == 0 && !br.is_null() {
                    GdipSetClipRectI(g, l, top, w, bottom - top, CombineModeReplace);
                    GdipFillPath(g, br as *mut GpBrush, inner);
                    GdipDeleteBrush(br as *mut GpBrush);
                }
            };
            if sunken(c, pal().bg) {
                tint(t, b, to_argb(x.btn_pressed, 42));
            } else {
                tint(t, t + h / 2, to_argb(rgb(255, 255, 255), x.gloss));
                tint(b - (h / 4).max(2), b, to_argb(x.cream_bot, 48));
            }
            GdipResetClip(g);
        }
        let stroke = |path: *mut GpPath, argb: u32| {
            let mut pen: *mut GpPen = std::ptr::null_mut();
            if !path.is_null() && GdipCreatePen1(argb, px as f32, UnitPixel, &mut pen) == 0 && !pen.is_null() {
                GdipDrawPath(g, pen, path);
                GdipDeletePen(pen);
            }
        };
        let is_hover = c == pal().hover;
        stroke(rim, to_argb(if is_hover || c == pal().active { x.btn_border } else { x.input_border }, 190));
        let glow = if is_hover { outline(half * 3.0) } else { std::ptr::null_mut() };
        stroke(glow, to_argb(x.btn_hover_orange, 175));
        for path in [rim, inner, glow] {
            if !path.is_null() { GdipDeletePath(path); }
        }
        GdipDeleteGraphics(g);
    }
}

fn luma(c: u32) -> u32 {
    ((c & 255) * 30 + (c >> 8 & 255) * 59 + (c >> 16 & 255) * 11) / 100
}

/// Darker than the window face reads as pressed (the pressed and focused fills).
fn sunken(c: u32, face: u32) -> bool {
    luma(c) + 8 < luma(face)
}

unsafe fn solid(dc: HDC, l: i32, t: i32, r: i32, b: i32, c: u32) {
    unsafe {
        let old = SetDCBrushColor(dc, c);
        FillRect(dc, &RECT { left: l, top: t, right: r, bottom: b }, GetStockObject(DC_BRUSH) as HBRUSH);
        SetDCBrushColor(dc, old);
    }
}

/// Call right after filling `r` with colour `c`; `rad` > 0 means a button, card or field rather than a plain area.
/// Does nothing in the other styles. Win7's gloss needs GDI+ started by the program.
///
/// # Safety
/// `dc` must be a valid device context for the whole call.
pub unsafe fn finish(dc: HDC, r: RECT, c: u32, rad: i32) {
    let s = style();
    // a scoped palette is a surface with its own painter (the XP taskbar), not a dialog
    if !matches!(s, Style::Win98 | Style::WinXp | Style::WinXpDark | Style::Win7) || scoped() {
        return;
    }
    let RECT { left: l, top: t, right, bottom: b } = r;
    let (w, h) = (right - l, b - t);
    unsafe {
        let px = (GetDeviceCaps(dc, LOGPIXELSX as _) / 96).max(1);
        if s.is_winxp() {
            xp_control_finish(dc, r, c, rad, px);
            return;
        }
        if s == Style::Win98 {
            if rad <= 0 {
                // a hairline separator gets its white twin: the etched groove
                if c == pal().line && h <= 2 * px && w > 8 * px {
                    solid(dc, l, b, right, b + px, rgb(255, 255, 255));
                } else if c == pal().line && w <= 2 * px && h > 8 * px {
                    solid(dc, right, t, right + px, b, rgb(255, 255, 255));
                }
                return;
            }
            // small marks, and dots or pills (the radius is the whole side), stay flat
            if w < 12 * px || h < 12 * px || rad >= w.min(h) {
                return;
            }
            let (white, light, dark, black) = (rgb(255, 255, 255), rgb(223, 223, 223), rgb(128, 128, 128), rgb(10, 10, 10));
            let [outer_tl, inner_tl, inner_br, outer_br] = if sunken(c, pal().bg) { [dark, black, light, white] } else { [white, light, dark, black] };
            for (i, tl, br) in [(0, outer_tl, outer_br), (px, inner_tl, inner_br)] {
                solid(dc, l + i, t + i, right - i, t + i + px, tl);
                solid(dc, l + i, t + i, l + i + px, b - i, tl);
                solid(dc, l + i, b - i - px, right - i, b - i, br);
                solid(dc, right - i - px, t + i, right - i, b - i, br);
            }
        } else if rad > 0 && rad < w.min(h) && w >= 12 * px && h >= 12 * px && h <= 56 * px {
            // glass: a lighter upper half and a thin bright rim; large panels stay plain
            let mut g: *mut GpGraphics = std::ptr::null_mut();
            if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
                return;
            }
            let white = |a: u32| a << 24 | 0x00FF_FFFF;
            let e = (rad / 2).clamp(px, w / 3);
            let mut br: *mut GpSolidFill = std::ptr::null_mut();
            GdipCreateSolidFill(white(36), &mut br);
            GdipFillRectangleI(g, br as *mut GpBrush, l + px, t + px, w - 2 * px, h / 2 - px);
            GdipSetSolidFillColor(br, white(70));
            for (x, y, cw, ch) in [(l + e, t, w - 2 * e, px), (l + e, b - px, w - 2 * e, px), (l, t + e, px, h - 2 * e), (right - px, t + e, px, h - 2 * e)] {
                GdipFillRectangleI(g, br as *mut GpBrush, x, y, cw, ch);
            }
            GdipDeleteBrush(br as *mut GpBrush);
            GdipDeleteGraphics(g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressed_fills_sink_and_hover_fills_do_not() {
        let face = rgb(192, 192, 192);
        assert!(sunken(rgb(160, 160, 160), face) && sunken(rgb(0, 0, 128), face));
        assert!(!sunken(face, face) && !sunken(rgb(212, 208, 200), face));
    }
}
