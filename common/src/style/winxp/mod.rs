//! Windows XP: the colours of the Luna Blue style and of its dark version, and pure multi-stop gradient helpers.
use super::{Pal, Style, mix, rgb, style};

mod tokens;
pub use tokens::{LUNA, NOIR, Tokens};

/// The colours of `s`: the dark set for Windows XP Dark, else Luna Blue.
pub fn of(s: Style) -> &'static Tokens {
    if s == Style::WinXpDark { &NOIR } else { &LUNA }
}

/// The colours of the style this program shows. Take them once per paint.
pub fn cur() -> &'static Tokens {
    of(style())
}

const fn bar_pal(x: &Tokens) -> Pal {
    Pal { bg: x.taskbar_top, line: x.tray_sep_light, hover: x.task_hover_top, active: x.task_act_top, accent: x.taskbar_dim, text: x.taskbar_ink, dim: x.taskbar_dim }
}
static LUNA_BAR: Pal = bar_pal(&LUNA);
static NOIR_BAR: Pal = bar_pal(&NOIR);

/// The palette for whatever is drawn on the taskbar itself: `pal()` is the window palette, black text on cream, which
/// cannot be read on the blue bar. Painters of the bar show it with `palette::scope`.
pub fn taskbar_pal(s: Style) -> &'static Pal {
    if s == Style::WinXpDark { &NOIR_BAR } else { &LUNA_BAR }
}

/// Linear two-stop vertical gradient sample at row `y` of height `h`.
pub fn gradient_row(top: u32, bot: u32, y: i32, h: i32) -> u32 {
    if h <= 1 {
        return top;
    }
    mix(top, bot, y.clamp(0, h - 1) as f32 / (h - 1) as f32)
}

/// Multi-stop Luna Blue glossy taskbar color at row `y` of height `h`.
pub fn taskbar_row_color(x: &Tokens, y: i32, h: i32) -> u32 {
    if h <= 1 {
        return x.taskbar_top;
    }
    let y = y.clamp(0, h - 1);
    if y == 0 {
        return x.taskbar_rim;
    }
    let t = y as f32 / (h - 1) as f32;
    if t < 0.18 {
        mix(x.taskbar_sheen, x.taskbar_top, t / 0.18)
    } else if t < 0.85 {
        mix(x.taskbar_top, x.taskbar_mid, (t - 0.18) / 0.67)
    } else {
        mix(x.taskbar_bot_hi, x.taskbar_bot, (t - 0.85) / 0.15)
    }
}

/// Multi-stop cyan system tray gradient color at row `y` of height `h`.
pub fn tray_row_color(x: &Tokens, y: i32, h: i32) -> u32 {
    if h <= 1 {
        return x.tray_mid_hi;
    }
    let y = y.clamp(0, h - 1);
    if y == 0 {
        return mix(x.tray_top, rgb(255, 255, 255), 0.25);
    }
    let t = y as f32 / (h - 1) as f32;
    if t < 0.22 {
        mix(x.tray_top, x.tray_mid_hi, t / 0.22)
    } else if t < 0.80 {
        mix(x.tray_mid_hi, x.tray_mid_lo, (t - 0.22) / 0.58)
    } else {
        mix(x.tray_mid_lo, x.tray_bot, (t - 0.80) / 0.20)
    }
}

/// Multi-stop Start button green gradient blended by hover (`0..1`) and press (`0..1`).
pub fn start_btn_row_color(x: &Tokens, y: i32, h: i32, hover: f32, press: f32) -> u32 {
    if h <= 1 {
        return x.start_norm_core;
    }
    let t = y.clamp(0, h - 1) as f32 / (h - 1) as f32;
    let norm = if y <= 0 {
        x.start_norm_rim
    } else if t < 0.22 {
        mix(x.start_norm_up, x.start_norm_core, t / 0.22)
    } else if t < 0.82 {
        mix(x.start_norm_core, x.start_norm_low, (t - 0.22) / 0.60)
    } else {
        mix(x.start_norm_low, x.start_norm_bot, (t - 0.82) / 0.18)
    };
    let hov = if y <= 0 {
        x.start_hover_rim
    } else if t < 0.25 {
        mix(x.start_hover_up, x.start_hover_bot, t / 0.25)
    } else {
        mix(x.start_hover_bot, x.start_norm_low, (t - 0.25) / 0.75)
    };
    let prs = if t < 0.35 {
        mix(x.start_press_top, x.start_press_mid, t / 0.35)
    } else {
        mix(x.start_press_mid, x.start_press_bot, (t - 0.35) / 0.65)
    };
    mix(mix(norm, hov, hover.clamp(0.0, 1.0)), prs, press.clamp(0.0, 1.0))
}

/// Taskbar window button gradient color for idle, hovered, active/focused, or flashing state.
pub fn task_btn_row_color(x: &Tokens, y: i32, h: i32, active: bool, hover: f32, attention: bool) -> u32 {
    if attention {
        return gradient_row(x.task_att_top, x.task_att_bot, y, h);
    }
    if active {
        return gradient_row(x.task_act_top, x.task_act_bot, y, h);
    }
    let idle = gradient_row(x.task_idle_top, x.task_idle_bot, y, h);
    let hov = gradient_row(x.task_hover_top, x.task_hover_bot, y, h);
    mix(idle, hov, hover.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradients_handle_tiny_heights_and_boundaries() {
        let x = &LUNA;
        assert_eq!(gradient_row(x.task_idle_top, x.task_idle_bot, 0, 1), x.task_idle_top);
        assert_eq!(gradient_row(x.task_idle_top, x.task_idle_bot, 0, 0), x.task_idle_top);
        assert_eq!(gradient_row(x.task_idle_top, x.task_idle_bot, -5, 10), x.task_idle_top);
        assert_eq!(gradient_row(x.task_idle_top, x.task_idle_bot, 99, 10), x.task_idle_bot);
        assert_eq!(taskbar_row_color(x, 0, 30), x.taskbar_rim);
        assert_eq!(taskbar_row_color(x, 29, 30), x.taskbar_bot);
        assert_eq!(taskbar_row_color(x, 0, 1), x.taskbar_top);
        assert_eq!(tray_row_color(x, 29, 30), x.tray_bot);
        assert_eq!(tray_row_color(x, 0, 1), x.tray_mid_hi);
    }

    #[test]
    fn button_states_produce_distinct_colors() {
        for x in [&LUNA, &NOIR] {
            let idle = task_btn_row_color(x, 10, 24, false, 0.0, false);
            let hov = task_btn_row_color(x, 10, 24, false, 1.0, false);
            let act = task_btn_row_color(x, 10, 24, true, 0.0, false);
            let att = task_btn_row_color(x, 10, 24, false, 0.0, true);
            assert_ne!(idle, hov);
            assert_ne!(idle, act);
            assert_ne!(idle, att);
            assert_ne!(act, att);

            let s_norm = start_btn_row_color(x, 8, 30, 0.0, 0.0);
            let s_hov = start_btn_row_color(x, 8, 30, 1.0, 0.0);
            let s_prs = start_btn_row_color(x, 8, 30, 0.0, 1.0);
            assert_ne!(s_norm, s_hov);
            assert_ne!(s_norm, s_prs);
            assert_ne!(s_hov, s_prs);
        }
    }
}
