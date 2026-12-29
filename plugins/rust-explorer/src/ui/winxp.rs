//! Windows XP Luna Blue chrome helpers for rust-explorer: toolbar gradient, active tab stripe, address box, and Common Tasks pane.
#![allow(unsafe_op_in_unsafe_fn)]

use super::*;
use winrust_common::style::winxp as xp;

/// True when the active style is Windows XP Luna Blue.
pub(crate) fn is_xp() -> bool {
    winrust_common::style::style().is_winxp()
}

/// Active title bar Luna Blue color.
pub(crate) const CAPTION_BLUE: u32 = xp::CAPTION_BLUE;
/// Active title bar outer frame border color.
pub(crate) const CAPTION_BORDER: u32 = xp::CAPTION_BORDER;
/// Task pane link ink.
pub(crate) const PANE_LINK: u32 = xp::PANE_LINK;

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
    let h = cr.bottom - cr.top;
    let mid = cr.top + h / 2;
    vgrad(dc, cr.left, cr.top, cr.right, mid, xp::CREAM_TOP, xp::CREAM_MID);
    vgrad(dc, cr.left, mid, cr.right, cr.bottom, xp::CREAM_MID, xp::CREAM_BOT);
    fill_rect_solid(dc, &rc(cr.left, cr.bottom - 1, cr.right, cr.bottom), pal().line);
}

/// Paints the iconic warm-orange top stripe on an active XP tab.
pub(crate) unsafe fn paint_tab_accent(dc: HDC, t: RECT, active: bool) {
    if !active || t.right <= t.left + 2 {
        return;
    }
    fill_rect_solid(dc, &rc(t.left + 1, t.top, t.right - 1, t.top + sc(2).max(2)), xp::TAB_ORANGE);
    fill_rect_solid(dc, &rc(t.left + 1, t.top + sc(2).max(2), t.right - 1, t.top + sc(3).max(3)), xp::TAB_ORANGE_HI);
}

/// Paints a crisp white XP address box with `#7F9DB9` (or `#316AC5` focused) border.
pub(crate) unsafe fn paint_address_box(dc: HDC, r: RECT, focused: bool) {
    let border = if focused { pal().accent } else { xp::INPUT_BORDER };
    fill(dc, r, border, sc(6));
    fill(dc, rc(r.left + 1, r.top + 1, r.right - 1, r.bottom - 1), rgb(255, 255, 255), sc(4));
}

/// Paints the iconic Windows XP Common Tasks pane vertical blue gradient.
pub(crate) unsafe fn paint_task_pane_bg(dc: HDC, cr: RECT) {
    vgrad(dc, cr.left, cr.top, cr.right, cr.bottom, xp::PANE_BG_TOP, xp::PANE_BG_BOT);
    fill_rect_solid(dc, &rc(cr.right - sc(1).max(1), cr.top, cr.right, cr.bottom), xp::PANE_EDGE);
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
    let left = sc(8);
    let top = y + sc(4);
    let bot = y + h;
    let r = rc(left, top, right, bot);
    fill_rect_solid(dc, &rc(left + sc(2), top, right - sc(2), bot), xp::PANE_HEAD_LEFT);
    hgrad(dc, left + 1, top + 1, right - 1, bot, xp::PANE_HEAD_LEFT, xp::PANE_HEAD_RIGHT);
    fill_rect_solid(dc, &rc(left + 1, top, right - 1, top + 1), rgb(255, 255, 255));
    fill_rect_solid(dc, &rc(left, top + 1, left + 1, bot), rgb(255, 255, 255));
    fill_rect_solid(dc, &rc(right - 1, top + 1, right, bot), xp::PANE_HEAD_RIGHT);
    let ink = if hot { rgb(66, 142, 255) } else { xp::PANE_LINK };
    SelectObject(dc, f_head);
    text(dc, title, rc(r.left + sc(10), top, r.right - sc(24), bot), ink, DT_LEFT);
    // Small circular blue-ringed chevron button at the right.
    let cx = r.right - sc(13);
    let cy = (top + bot) / 2;
    let rad = sc(8).max(6);
    fill(dc, rc(cx - rad, cy - rad, cx + rad, cy + rad), rgb(255, 255, 255), rad * 2);
    fill(dc, rc(cx - rad + 1, cy - rad + 1, cx + rad - 1, cy + rad - 1), if hot { rgb(232, 240, 255) } else { xp::PANE_CARD }, rad * 2);
    SelectObject(dc, f_glyph);
    let chevron = if folded { "\u{E76C}" } else { "\u{E70D}" };
    text(dc, chevron, rc(cx - rad, cy - rad, cx + rad, cy + rad), ink, DT_CENTER);
}

/// Paints a row inside an XP Common Tasks card (`#D6DFF7` body with crisp white side edges).
pub(crate) unsafe fn paint_task_row_bg(dc: HDC, r: RECT, active: bool, hot: bool) {
    fill_rect_solid(dc, &r, xp::PANE_CARD);
    fill_rect_solid(dc, &rc(r.left, r.top, r.left + 1, r.bottom), rgb(255, 255, 255));
    fill_rect_solid(dc, &rc(r.right - 1, r.top, r.right, r.bottom), rgb(255, 255, 255));
    if active {
        fill(dc, rc(r.left + sc(2), r.top + sc(1), r.right - sc(2), r.bottom - sc(1)), pal().accent, sc(3));
    } else if hot {
        fill(dc, rc(r.left + sc(2), r.top + sc(1), r.right - sc(2), r.bottom - sc(1)), mix(xp::PANE_CARD, rgb(255, 255, 255), 0.55), sc(3));
    }
}
