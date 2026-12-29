//! What Windows 98, XP, and 7 add on top of a flat fill: 3D bevels, Luna buttons, etched lines, or Aero glass. Win7 Dark stays flat.
use super::{Style, pal, rgb, style, winxp};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::{Gdi::*, GdiPlus::*};

fn to_argb(c: u32, a: u8) -> u32 {
    (a as u32) << 24 | (c & 255) << 16 | (c & 0xFF00) | (c >> 16 & 255)
}

unsafe fn xp_control_finish(dc: HDC, r: RECT, c: u32, rad: i32, px: i32) {
    let RECT { left: l, top: t, right, bottom: b } = r;
    let (w, h) = (right - l, b - t);
    if rad <= 0 {
        if c == pal().line && h <= 2 * px && w > 8 * px {
            unsafe { solid(dc, l, b, right, b + px, rgb(255, 255, 255)) };
        } else if c == pal().line && w <= 2 * px && h > 8 * px {
            unsafe { solid(dc, right, t, right + px, b, rgb(255, 255, 255)) };
        }
        return;
    }
    if w < 12 * px || h < 12 * px || h > 64 * px || rad >= w.min(h) {
        return;
    }
    unsafe {
        let mut g: *mut GpGraphics = std::ptr::null_mut();
        if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
            return;
        }
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        let d = (rad.min(6 * px) as f32).min(w as f32).min(h as f32).max(1.0);
        let (x, y, wf, hf) = (l as f32, t as f32, w as f32, h as f32);
        let mut path: *mut GpPath = std::ptr::null_mut();
        if GdipCreatePath(FillModeAlternate, &mut path) != 0 || path.is_null() {
            GdipDeleteGraphics(g);
            return;
        }
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + wf - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + wf - d, y + hf - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + hf - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);

        let is_hover = c == pal().hover;
        let is_sunken = sunken(c, pal().bg);
        let mut br: *mut GpSolidFill = std::ptr::null_mut();
        if is_sunken {
            if GdipCreateSolidFill(to_argb(winxp::BTN_PRESSED, 42), &mut br) == 0 && !br.is_null() {
                GdipFillRectangleI(g, br as *mut GpBrush, l + px, t + px, w - 2 * px, h - 2 * px);
            }
        } else if GdipCreateSolidFill(0x46FF_FFFF, &mut br) == 0 && !br.is_null() {
            GdipFillRectangleI(g, br as *mut GpBrush, l + px, t + px, w - 2 * px, (h / 2 - px).max(1));
            GdipSetSolidFillColor(br, to_argb(winxp::CREAM_BOT, 48));
            GdipFillRectangleI(g, br as *mut GpBrush, l + px, b - (h / 4).max(2), w - 2 * px, (h / 4).max(1) - px);
        }
        if !br.is_null() {
            GdipDeleteBrush(br as *mut GpBrush);
        }
        let border_col = if is_hover || c == pal().active { winxp::BTN_BORDER } else { winxp::INPUT_BORDER };
        let mut pen: *mut GpPen = std::ptr::null_mut();
        if GdipCreatePen1(to_argb(border_col, 190), px as f32, UnitPixel, &mut pen) == 0 && !pen.is_null() {
            GdipDrawPath(g, pen, path);
            GdipDeletePen(pen);
        }
        if is_hover {
            let mut glow: *mut GpPen = std::ptr::null_mut();
            if GdipCreatePen1(to_argb(winxp::BTN_HOVER_ORANGE, 175), px as f32, UnitPixel, &mut glow) == 0 && !glow.is_null() {
                GdipDrawRectangleI(g, glow, l + px, t + px, w - 2 * px - 1, h - 2 * px - 1);
                GdipDeletePen(glow);
            }
        }
        GdipDeletePath(path);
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
    if !matches!(s, Style::Win98 | Style::WinXp | Style::Win7) {
        return;
    }
    let RECT { left: l, top: t, right, bottom: b } = r;
    let (w, h) = (right - l, b - t);
    unsafe {
        let px = (GetDeviceCaps(dc, LOGPIXELSX as _) / 96).max(1);
        if s == Style::WinXp {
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
