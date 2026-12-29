//! Windows XP Luna Blue chrome helpers for rust-explorer: toolbar gradient, active tab stripe, address box, and Common Tasks pane.
#![allow(unsafe_op_in_unsafe_fn)]

use super::*;
use winrust_common::style::winxp as xp;

/// True when the active style is Windows XP Luna Blue.
pub(crate) fn is_xp() -> bool {
    winrust_common::style::style().is_winxp()
}

/// The colours of the Windows XP style shown, light or dark.
pub(crate) fn colors() -> &'static xp::Tokens {
    xp::cur()
}

unsafe fn vgrad(dc: HDC, l: i32, t: i32, r: i32, b: i32, top: u32, bot: u32) {
    let h = b - t;
    for y in 0..h {
        fill_rect_solid(dc, &rc(l, t + y, r, t + y + 1), xp::gradient_row(top, bot, y, h));
    }
}

unsafe fn hgrad(dc: HDC, l: i32, t: i32, r: i32, b: i32, left: u32, right: u32) {
    let w = r - l;
    let step = sc(2).max(1);
    let mut x = 0;
    while x < w {
        let t_f = if w > 1 { x as f32 / (w - 1) as f32 } else { 0.0 };
        let c = mix(left, right, t_f);
        fill_rect_solid(dc, &rc(l + x, t, (l + x + step).min(r), b), c);
        x += step;
    }
}

/// Paints the classic XP Luna cream vertical gradient across the explorer chrome/toolbar.
pub(crate) unsafe fn paint_toolbar_bg(dc: HDC, cr: RECT) {
    let x = colors();
    let h = cr.bottom - cr.top;
    let mid = cr.top + h / 2;
    vgrad(dc, cr.left, cr.top, cr.right, mid, x.cream_top, x.cream_mid);
    vgrad(dc, cr.left, mid, cr.right, cr.bottom, x.cream_mid, x.cream_bot);
    fill_rect_solid(dc, &rc(cr.left, cr.bottom - 1, cr.right, cr.bottom), pal().line);
}

/// Paints the iconic warm-orange top stripe on an active XP tab.
pub(crate) unsafe fn paint_tab_accent(dc: HDC, t: RECT, active: bool) {
    if !active || t.right <= t.left + 2 {
        return;
    }
    let x = colors();
    fill_rect_solid(dc, &rc(t.left + 1, t.top, t.right - 1, t.top + sc(2).max(2)), x.tab_orange);
    fill_rect_solid(dc, &rc(t.left + 1, t.top + sc(2).max(2), t.right - 1, t.top + sc(3).max(3)), x.tab_orange_hi);
}

/// Paints a crisp white XP address box with `#7F9DB9` (or `#316AC5` focused) border.
pub(crate) unsafe fn paint_address_box(dc: HDC, r: RECT, focused: bool) {
    let x = colors();
    let border = if focused { pal().accent } else { x.input_border };
    fill(dc, r, border, sc(6));
    fill(dc, rc(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1), listbg(), sc(4));
}

/// Paints the iconic Windows XP Common Tasks pane vertical blue gradient.
pub(crate) unsafe fn paint_task_pane_bg(dc: HDC, cr: RECT) {
    let x = colors();
    vgrad(dc, cr.left, cr.top, cr.right, cr.bottom, x.pane_bg_top, x.pane_bg_bot);
    fill_rect_solid(dc, &rc(cr.right - sc(1).max(1), cr.top, cr.right, cr.bottom), x.pane_edge);
}

/// Paints a rounded-top white-to-periwinkle XP task section header bar.
pub(crate) unsafe fn paint_task_section_header(
    dc: HDC,
    y: i32,
    right: i32,
    h: i32,
    title: &str,
    folded: bool,
    hot: bool,
    f_head: HFONT,
    f_glyph: HFONT,
) {
    let x = colors();
    let left = sc(8);
    let top = y + sc(4);
    let bot = y + h;
    let r = rc(left, top, right, bot);
    fill_rect_solid(dc, &rc(left + sc(2), top, right - sc(2), bot), x.pane_head_left);
    hgrad(dc, left + 1, top + 1, right - 1, bot, x.pane_head_left, x.pane_head_right);
    fill_rect_solid(dc, &rc(left + 1, top, right - 1, top + 1), x.pane_rim);
    fill_rect_solid(dc, &rc(left, top + 1, left + 1, bot), x.pane_rim);
    fill_rect_solid(dc, &rc(right - 1, top + 1, right, bot), x.pane_head_right);
    let ink = if hot { x.pane_link_hot } else { x.pane_link };
    SelectObject(dc, f_head);
    text(dc, title, rc(r.left + sc(10), top, r.right - sc(24), bot), ink, DT_LEFT);
    // Small circular blue-ringed chevron button at the right.
    let cx = r.right - sc(13);
    let cy = (top + bot) / 2;
    let rad = sc(8).max(6);
    fill(dc, rc(cx - rad, cy - rad, cx + rad, cy + rad), x.pane_rim, rad * 2);
    fill(dc, rc(cx - rad + 1, cy - rad + 1, cx + rad - 1, cy + rad - 1), if hot { mix(x.pane_card, x.pane_rim, 0.55) } else { x.pane_card }, rad * 2);
    SelectObject(dc, f_glyph);
    let chevron = if folded { "\u{E76C}" } else { "\u{E70D}" };
    text(dc, chevron, rc(cx - rad, cy - rad, cx + rad, cy + rad), ink, DT_CENTER);
}

/// Paints a row inside an XP Common Tasks card (`#D6DFF7` body with crisp white side edges).
pub(crate) unsafe fn paint_task_row_bg(dc: HDC, r: RECT, active: bool, hot: bool) {
    let x = colors();
    fill_rect_solid(dc, &r, x.pane_card);
    fill_rect_solid(dc, &rc(r.left, r.top, r.left + 1, r.bottom), x.pane_rim);
    fill_rect_solid(dc, &rc(r.right - 1, r.top, r.right, r.bottom), x.pane_rim);
    if active {
        fill(dc, rc(r.left + sc(2), r.top + sc(1), r.right - sc(2), r.bottom - sc(1)), x.select, sc(3));
    } else if hot {
        fill(dc, rc(r.left + sc(2), r.top + sc(1), r.right - sc(2), r.bottom - sc(1)), mix(x.pane_card, x.pane_rim, 0.55), sc(3));
    }
}
