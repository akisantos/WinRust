//! Windows XP Luna Blue two-column Start menu painter.
//! Header: blue gradient banner with framed user avatar and orange accent rule.
//! Left column: crisp white `#FFFFFF` list of pinned and all apps with Luna Blue selection.
//! Right column: pale ice-blue `#D3E5FA` system links with `#0A246A` navy text.
//! Footer: blue gradient bar with Shut Down split button and iconic red badge.

use super::*;
use super::layout::{divider_x, footer_rect, rows_bottom, search_rect, shutdown_rect};
use winrust_common::style::winxp as xp;

unsafe fn solid_rect(dc: HDC, l: i32, t: i32, r: i32, b: i32, c: u32) {
    if r <= l || b <= t {
        return;
    }
    let old = SetDCBrushColor(dc, c);
    FillRect(dc, &RECT { left: l, top: t, right: r, bottom: b }, GetStockObject(DC_BRUSH) as HBRUSH);
    SetDCBrushColor(dc, old);
}

unsafe fn vgrad(dc: HDC, l: i32, t: i32, r: i32, b: i32, top: u32, bot: u32) {
    let h = b - t;
    for y in 0..h {
        solid_rect(dc, l, t + y, r, t + y + 1, xp::gradient_row(top, bot, y, h));
    }
}

/// Paints the Windows XP Luna Blue two-column Start menu.
pub(crate) unsafe fn paint_start_winxp(dc: HDC, _k: Kind, w: i32, h: i32, f_txt: HFONT, f_small: HFONT, f_glyph: HFONT, f_semi: HFONT, f_title: HFONT) {
    let over = OVER.get();
    let q = QUERY.with_borrow(|q| q.clone());
    let q_empty = q.is_empty();
    let (pw, ph) = (sc(w), sc(h));
    let border = sc(2).max(2);
    let head_h = sc(XP_TOP_MARGIN - 6);
    let foot_h = sc(XP_FOOTER_H);
    let body_top = head_h;
    let body_bot = (ph - foot_h).max(body_top);
    let dx = divider_x();

    // Header: Luna Blue glossy banner with framed avatar and username.
    let mid_y = head_h / 2;
    vgrad(dc, 0, 0, pw, mid_y, xp::MENU_HEAD_TOP, xp::MENU_HEAD_MID);
    vgrad(dc, 0, mid_y, pw, head_h, xp::MENU_HEAD_MID, xp::MENU_HEAD_BOT);
    solid_rect(dc, 0, head_h - sc(2).max(2), pw, head_h, xp::MENU_ORANGE_RULE);

    let av = sc(40);
    let av_x = sc(14);
    let av_y = (head_h - sc(2) - av) / 2;
    solid_rect(dc, av_x - sc(2), av_y - sc(2), av_x + av + sc(2), av_y + av + sc(2), xp::MENU_BORDER);
    solid_rect(dc, av_x - sc(1), av_y - sc(1), av_x + av + sc(1), av_y + av + sc(1), rgb(255, 255, 255));
    vgrad(dc, av_x, av_y, av_x + av, av_y + av, xp::PANE_BG_TOP, xp::MENU_HEAD_TOP);
    SelectObject(dc, f_glyph);
    text(dc, "\u{E77B}", RECT { left: av_x, top: av_y, right: av_x + av, bottom: av_y + av }, rgb(255, 255, 255), DT_CENTER | DT_VCENTER);

    let user = std::env::var("USERNAME").unwrap_or_else(|_| "User".into());
    SelectObject(dc, f_title);
    let urect = RECT { left: av_x + av + sc(14), top: 0, right: pw - sc(16), bottom: head_h - sc(2) };
    text(dc, &user, RECT { left: urect.left + sc(1), top: urect.top + sc(1), right: urect.right + sc(1), bottom: urect.bottom + sc(1) }, xp::MENU_BORDER, DT_LEFT | DT_VCENTER);
    text(dc, &user, urect, rgb(255, 255, 255), DT_LEFT | DT_VCENTER);

    // Body: left white column, vertical blue divider, right ice-blue column.
    solid_rect(dc, 0, body_top, dx, body_bot, xp::MENU_LEFT_BG);
    solid_rect(dc, dx, body_top, dx + sc(1).max(1), body_bot, xp::MENU_DIVIDER);
    solid_rect(dc, dx + sc(1).max(1), body_top, pw, body_bot, xp::MENU_RIGHT_BG);

    // Left column: pinned apps + programs.
    let sy = SCROLL_Y.get();
    let f = crate::fly::filtered();
    let pin_items = lock_pins().items.clone();
    warm_pin_names(&pin_items);
    let apps = lock_apps();
    let pin_n = visible_pin_count(q_empty).min(pin_items.len());
    let clip = RECT { left: sc(MARGIN - 4), top: sc(top_margin()), right: sc(MARGIN + LEFT_W + 4), bottom: sc(rows_bottom(h)) };
    let saved = SaveDC(dc);
    IntersectClipRect(dc, clip.left, clip.top, clip.right, clip.bottom);
    SelectObject(dc, f_txt);
    for i in 0..pin_n {
        let Some(rc) = row_clip(left_row(i, sy), h) else { continue };
        let lit = SEL.get() == i || over == Some(Act::PinItem(i));
        if lit {
            fill(dc, rc, xp::MENU_HEAD_TOP, sc(3));
        }
        draw_xp_pinned_item(dc, rc, &pin_items[i], apps.as_ref(), lit, f_txt, f_glyph);
    }
    for i in 0..f.len() {
        let Some(rc) = row_clip(left_row(pin_n + i, sy), h) else { continue };
        let Some(&ai) = f.get(i) else { continue };
        let Some(app) = apps.get(ai) else { continue };
        let lit = SEL.get() == pin_n + i || over == Some(Act::App(i));
        if lit {
            fill(dc, rc, xp::MENU_HEAD_TOP, sc(3));
        }
        let px = start_icon_sizes().list;
        draw_xp_row_icon(dc, rc, cached_icon(&app.path, px), px);
        let ink = if lit { rgb(255, 255, 255) } else { rgb(0, 0, 0) };
        text(dc, &app.name, RECT { left: rc.left + sc(52), top: rc.top, right: rc.right - sc(12), bottom: rc.bottom }, ink, DT_LEFT | DT_VCENTER);
    }
    RestoreDC(dc, saved);

    // Search box in left column.
    if show_start_search() {
        let sr = search_rect(h);
        let search_hot = over == Some(Act::Keyboard);
        solid_rect(dc, sr.left, sr.top, sr.right, sr.bottom, xp::INPUT_BORDER);
        solid_rect(dc, sr.left + 1, sr.top + 1, sr.right - 1, sr.bottom - 1, rgb(255, 255, 255));
        SelectObject(dc, f_glyph);
        text(dc, "\u{E721}", RECT { left: sr.left + sc(12), top: sr.top, right: sr.left + sc(38), bottom: sr.bottom }, xp::PANE_LINK, DT_CENTER | DT_VCENTER);
        SelectObject(dc, f_txt);
        let field = RECT { left: sr.left + sc(48), top: sr.top, right: sr.right - sc(KEYBOARD_W), bottom: sr.bottom };
        if !ime::paint(dc, &q, field) {
            text(dc, t!("Введите для поиска", "Type to search apps", ja: "アプリを検索", pt: "Digite para pesquisar apps", zh: "输入以搜索应用", cs: "Vyhledejte aplikace", es: "Escribe para buscar aplicaciones", de: "Tippen, um Apps zu suchen", fr: "Saisissez du texte pour rechercher des applications", tr: "Uygulama aramak için yazın", tw: "輸入以搜尋應用程式", ko: "앱 검색", uk: "Введіть для пошуку програм", ar: "اكتب للبحث في التطبيقات", pl: "Pisz, aby wyszukać aplikacje"), field, rgb(110, 110, 110), DT_LEFT | DT_VCENTER);
        }
        SelectObject(dc, f_glyph);
        text(dc, "\u{E765}", keyboard_rect(h), if search_hot { xp::MENU_HEAD_TOP } else { rgb(90, 90, 90) }, DT_CENTER | DT_VCENTER);
    }

    // Right column: ice-blue system links.
    for (j, &li) in crate::fly::win7_links(h).iter().enumerate() {
        let rc = link_rect(j, w);
        let Some(&(glyph, _, label, _, _, _, _)) = i18n::style::START_LINKS.get(li) else { continue };
        let hot = over == Some(Act::Link(li as u8));
        if hot {
            fill(dc, rc, rgb(49, 106, 197), sc(3));
        }
        let ink = if hot { rgb(255, 255, 255) } else { xp::MENU_RIGHT_INK };
        SelectObject(dc, f_glyph);
        text(dc, glyph, RECT { left: rc.left + sc(8), top: rc.top, right: rc.left + sc(34), bottom: rc.bottom }, ink, DT_CENTER | DT_VCENTER);
        SelectObject(dc, f_semi);
        text(dc, label, RECT { left: rc.left + sc(44), top: rc.top, right: rc.right - sc(8), bottom: rc.bottom }, ink, DT_LEFT | DT_VCENTER);
    }

    // Footer: Luna Blue gradient with power actions.
    vgrad(dc, 0, body_bot, pw, ph, xp::MENU_FOOT_TOP, xp::MENU_FOOT_BOT);
    solid_rect(dc, 0, body_bot, pw, body_bot + sc(1).max(1), xp::MENU_FOOT_HI);

    if asks_power() {
        let pv = CONFIRM.get() as u8;
        let (cancel, go) = confirm_rects(w, h);
        let shift = ph - sc(XP_FOOTER_H) + sc(6);
        let cb = RECT { top: shift, bottom: ph - sc(6), ..cancel };
        let gb = RECT { top: shift, bottom: ph - sc(6), ..go };
        fill(dc, cb, if over == Some(Act::PowerNo) { xp::TASK_HOVER_TOP } else { xp::TASK_IDLE_TOP }, sc(4));
        fill(dc, gb, if over == Some(Act::PowerGo(pv)) { xp::CLOSE_RED_TOP } else { xp::POWER_RED }, sc(4));
        SelectObject(dc, f_small);
        text(dc, crate::power_cancel(), cb, rgb(255, 255, 255), DT_CENTER | DT_VCENTER);
        text(dc, crate::power_verb(pv), gb, rgb(255, 255, 255), DT_CENTER | DT_VCENTER);
    } else {
        paint_xp_shutdown(dc, w, h, over, f_txt, f_glyph);
    }

    // Subtle footer hint on left side (note or confirmation prompt).
    let hint = if let pv @ 0..=6 = CONFIRM.get() {
        crate::power_question(pv as u8).to_string()
    } else {
        NOTE.with_borrow(|n| n.clone())
    };
    if !hint.is_empty() {
        SelectObject(dc, f_small);
        let fr = footer_rect(w, h);
        text(dc, &hint, RECT { right: sc(MARGIN + LEFT_W), ..fr }, rgb(235, 244, 255), DT_LEFT | DT_VCENTER | DT_END_ELLIPSIS);
    }

    // Power popup menu (classic white popup with Luna border and blue hover).
    if POWER_MENU.get() && !asks_power() {
        let pw_list = power_order();
        let n = power_menu_rows(w, h, pw_list.len());
        if n > 0 {
            let menu = power_menu_rect(w, h, n);
            winrust_common::dwrite::flush_text_frame();
            solid_rect(dc, menu.left, menu.top, menu.right, menu.bottom, xp::MENU_BORDER);
            solid_rect(dc, menu.left + 1, menu.top + 1, menu.right - 1, menu.bottom - 1, rgb(255, 255, 255));
            for (i, &pwr) in pw_list.iter().take(n).enumerate() {
                let rc = power_menu_row(menu, i);
                let hot = over == Some(Act::Power(pwr));
                if hot {
                    solid_rect(dc, rc.left, rc.top, rc.right, rc.bottom, rgb(49, 106, 197));
                }
                let ink = if hot { rgb(255, 255, 255) } else { rgb(0, 0, 0) };
                SelectObject(dc, f_glyph);
                text(dc, power_face(pwr).0, RECT { left: rc.left + sc(8), right: rc.left + sc(38), ..rc }, ink, DT_CENTER | DT_VCENTER);
                SelectObject(dc, f_txt);
                text(dc, crate::power_verb(pwr), RECT { left: rc.left + sc(44), right: rc.right - sc(8), ..rc }, ink, DT_LEFT | DT_VCENTER);
            }
        }
    }

    if q_empty {
        paint_open_group(dc, w, h, apps.as_slice(), rgb(255, 255, 255), f_small, f_txt, f_title, start_icon_sizes().pin, None);
    }

    // Outer 2px Luna Blue frame.
    solid_rect(dc, 0, 0, pw, border, xp::MENU_BORDER);
    solid_rect(dc, 0, ph - border, pw, ph, xp::MENU_BORDER);
    solid_rect(dc, 0, 0, border, ph, xp::MENU_BORDER);
    solid_rect(dc, pw - border, 0, pw, ph, xp::MENU_BORDER);
}

unsafe fn paint_xp_shutdown(dc: HDC, w: i32, h: i32, over: Option<Act>, f_txt: HFONT, f_glyph: HFONT) {
    let main = shutdown_main_rect(w, h);
    let arrow = shutdown_arrow_rect(w, h);
    let full = shutdown_rect(w, h);
    let badge = sc(24);
    let bx = main.left + sc(8);
    let by = full.top + (full.bottom - full.top - badge) / 2;
    let hot_main = over == Some(Act::Power(3));
    let hot_arr = over == Some(Act::PowerMenu);
    if hot_main {
        fill(dc, main, xp::TASK_HOVER_TOP, sc(4));
    }
    if hot_arr {
        fill(dc, arrow, xp::TASK_HOVER_TOP, sc(4));
    }
    // Iconic XP red square power badge.
    solid_rect(dc, bx - 1, by - 1, bx + badge + 1, by + badge + 1, rgb(255, 255, 255));
    vgrad(dc, bx, by, bx + badge, by + badge, xp::CLOSE_RED_TOP, xp::CLOSE_RED_BOT);
    SelectObject(dc, f_glyph);
    text(dc, "\u{E7E8}", RECT { left: bx, top: by, right: bx + badge, bottom: by + badge }, rgb(255, 255, 255), DT_CENTER | DT_VCENTER);
    SelectObject(dc, f_txt);
    text(dc, crate::power_verb(3), RECT { left: bx + badge + sc(10), top: main.top, right: main.right - sc(4), bottom: main.bottom }, rgb(255, 255, 255), DT_LEFT | DT_VCENTER | DT_END_ELLIPSIS);
    SelectObject(dc, f_glyph);
    text(dc, "\u{E70E}", arrow, rgb(255, 255, 255), DT_CENTER | DT_VCENTER);
}

unsafe fn draw_xp_pinned_item(dc: HDC, rc: RECT, item: &crate::start_pins::StartItem, apps: &[crate::fly::start::AppEntry], lit: bool, f_txt: HFONT, f_glyph: HFONT) {
    let px = start_icon_sizes().list;
    let icon_of = |path: &str| -> HICON {
        apps.iter().find(|a| a.path_str.eq_ignore_ascii_case(path)).map_or_else(|| cached_icon(&wide(path), px), |a| cached_icon(&a.path, px))
    };
    let ink = if lit { rgb(255, 255, 255) } else { rgb(0, 0, 0) };
    let label = |right: i32| RECT { left: rc.left + sc(52), top: rc.top, right: rc.right - sc(right), bottom: rc.bottom };
    match item {
        crate::start_pins::StartItem::App(path) => {
            draw_xp_row_icon(dc, rc, icon_of(path), px);
            text(dc, &app_name_for_path(apps, path), label(12), ink, DT_LEFT | DT_VCENTER);
        }
        crate::start_pins::StartItem::Group { name, apps: members } => {
            draw_xp_row_icon(dc, rc, members.first().map_or(null_mut(), |p| icon_of(p)), px);
            let title = if name.trim().is_empty() { t!("Группа", "Group", ar: "مجموعة", ja: "グループ", pt: "Grupo", zh: "组", cs: "Skupina", es: "Grupo", de: "Gruppe", fr: "Groupe", tr: "Grup", tw: "群組", ko: "그룹", uk: "Група", pl: "Grupa") } else { name.as_str() };
            text(dc, title, label(30), ink, DT_LEFT | DT_VCENTER | DT_END_ELLIPSIS);
            SelectObject(dc, f_glyph);
            text(dc, "\u{E76C}", RECT { left: rc.right - sc(30), top: rc.top, right: rc.right - sc(10), bottom: rc.bottom }, if lit { rgb(255, 255, 255) } else { xp::PANE_LINK }, DT_CENTER | DT_VCENTER);
            SelectObject(dc, f_txt);
        }
    }
}

unsafe fn draw_xp_row_icon(dc: HDC, rc: RECT, ic: HICON, px: i32) {
    if ic.is_null() {
        return;
    }
    let isz = px.min(rc.bottom - rc.top - sc(8)).max(sc(16));
    let ix = rc.left + sc(12);
    let iy = rc.top + (rc.bottom - rc.top - isz) / 2;
    crate::mac::draw_icon(dc, ic, ix as f32, iy as f32, isz as f32, 0.0);
}
