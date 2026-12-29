//! Windows XP Luna Blue design tokens and pure multi-stop gradient helpers.
use super::{mix, rgb};

// ---- Window chrome & dialog surfaces ----
pub const CAPTION_BLUE: u32 = rgb(0, 85, 234);       // #0055EA active title bar
pub const CAPTION_BLUE_END: u32 = rgb(40, 116, 236); // #2874EC title highlight
pub const CAPTION_BORDER: u32 = rgb(0, 60, 165);     // #003CA5 outer window border
pub const CREAM_TOP: u32 = rgb(248, 247, 242);       // #F8F7F2 toolbar top
pub const CREAM_MID: u32 = rgb(236, 233, 216);       // #ECE9D8 Luna dialog face
pub const CREAM_BOT: u32 = rgb(225, 220, 199);       // #E1DCC7 toolbar bottom
pub const INPUT_BORDER: u32 = rgb(127, 157, 185);    // #7F9DB9 textbox border
pub const BTN_BORDER: u32 = rgb(0, 60, 116);         // #003C74 push button border
pub const BTN_HOVER_ORANGE: u32 = rgb(248, 179, 48); // #F8B330 warm inner hover rim
pub const BTN_PRESSED: u32 = rgb(214, 208, 190);     // #D6D0BE sunken face
pub const TAB_ORANGE: u32 = rgb(230, 139, 44);       // #E68B2C active tab top stripe
pub const TAB_ORANGE_HI: u32 = rgb(255, 199, 60);    // #FFC73C active tab highlight

// ---- Caption buttons ----
pub const CLOSE_RED_TOP: u32 = rgb(232, 104, 80);    // #E86850
pub const CLOSE_RED_BOT: u32 = rgb(201, 49, 26);     // #C9311A
pub const CLOSE_RED_HI: u32 = rgb(244, 138, 116);
pub const BTN_BLUE_TOP: u32 = rgb(61, 137, 248);     // #3D89F8
pub const BTN_BLUE_BOT: u32 = rgb(25, 83, 202);      // #1953CA
pub const BTN_BLUE_HI: u32 = rgb(104, 166, 252);

// ---- Taskbar (Luna Blue Gloss) ----
pub const TASKBAR_RIM: u32 = rgb(49, 104, 213);      // #3168D5 top rim
pub const TASKBAR_SHEEN: u32 = rgb(73, 147, 230);    // #4993E6 upper gloss
pub const TASKBAR_TOP: u32 = rgb(36, 93, 218);       // #245DDA core body start
pub const TASKBAR_MID: u32 = rgb(31, 83, 201);       // #1F53C9 core body end
pub const TASKBAR_BOT_HI: u32 = rgb(25, 65, 165);    // #1941A5 bottom bevel start
pub const TASKBAR_BOT: u32 = rgb(21, 54, 140);       // #15368C bottom edge
pub const TASKBAR_INK: u32 = rgb(255, 255, 255);     // #FFFFFF primary taskbar text
pub const TASKBAR_DIM: u32 = rgb(212, 232, 255);     // #D4E8FF secondary taskbar text

// ---- Taskbar window buttons ----
pub const TASK_IDLE_TOP: u32 = rgb(61, 131, 240);    // #3D83F0
pub const TASK_IDLE_BOT: u32 = rgb(46, 109, 224);    // #2E6DE0
pub const TASK_IDLE_HI: u32 = rgb(99, 160, 248);     // #63A0F8
pub const TASK_IDLE_BORDER: u32 = rgb(28, 78, 168);  // #1C4EA8
pub const TASK_HOVER_TOP: u32 = rgb(83, 151, 250);   // #5397FA
pub const TASK_HOVER_BOT: u32 = rgb(58, 127, 240);   // #3A7FF0
pub const TASK_ACT_TOP: u32 = rgb(22, 66, 168);      // #1642A8 sunken navy
pub const TASK_ACT_BOT: u32 = rgb(30, 82, 191);      // #1E52BF
pub const TASK_ACT_BORDER: u32 = rgb(14, 46, 122);   // #0E2E7A
pub const TASK_ATT_TOP: u32 = rgb(247, 140, 38);     // #F78C26 XP orange flash
pub const TASK_ATT_BOT: u32 = rgb(229, 107, 15);     // #E56B0F
pub const TASK_ATT_BORDER: u32 = rgb(156, 68, 6);

// ---- Start button (flush-left green pill) ----
pub const START_NORM_RIM: u32 = rgb(146, 212, 120);   // #92D478
pub const START_NORM_UP: u32 = rgb(91, 185, 80);      // #5BB950
pub const START_NORM_CORE: u32 = rgb(60, 159, 54);    // #3C9F36
pub const START_NORM_LOW: u32 = rgb(43, 132, 37);     // #2B8425
pub const START_NORM_BOT: u32 = rgb(30, 107, 26);     // #1E6B1A
pub const START_BORDER: u32 = rgb(29, 90, 27);        // #1D5A1B
pub const START_SHADOW: u32 = rgb(25, 82, 22);        // #195216 text shadow
pub const START_HOVER_RIM: u32 = rgb(183, 238, 156);  // #B7EE9C
pub const START_HOVER_UP: u32 = rgb(105, 206, 92);    // #69CE5C
pub const START_HOVER_BOT: u32 = rgb(61, 176, 55);    // #3DB037
pub const START_PRESS_TOP: u32 = rgb(24, 80, 20);     // #185014
pub const START_PRESS_MID: u32 = rgb(35, 110, 30);    // #236E1E
pub const START_PRESS_BOT: u32 = rgb(46, 139, 40);    // #2E8B28

// ---- Four-color XP flag ----
pub const FLAG_RED: u32 = rgb(241, 81, 27);           // #F1511B
pub const FLAG_GREEN: u32 = rgb(128, 204, 40);        // #80CC28
pub const FLAG_BLUE: u32 = rgb(0, 173, 239);          // #00ADEF
pub const FLAG_YELLOW: u32 = rgb(251, 188, 9);        // #FBBC09

// ---- System tray (cyan gradient well) ----
pub const TRAY_SEP_DARK: u32 = rgb(9, 91, 201);       // #095BC9
pub const TRAY_SEP_LIGHT: u32 = rgb(25, 185, 243);    // #19B9F3
pub const TRAY_TOP: u32 = rgb(22, 163, 241);          // #16A3F1
pub const TRAY_MID_HI: u32 = rgb(18, 144, 233);       // #1290E9
pub const TRAY_MID_LO: u32 = rgb(15, 130, 226);       // #0F82E2
pub const TRAY_BOT: u32 = rgb(11, 106, 201);          // #0B6AC9

// ---- Start menu (two-column Luna) ----
pub const MENU_BORDER: u32 = rgb(14, 79, 196);        // #0E4FC4
pub const MENU_HEAD_TOP: u32 = rgb(27, 100, 214);     // #1B64D6
pub const MENU_HEAD_MID: u32 = rgb(61, 136, 230);     // #3D88E6
pub const MENU_HEAD_BOT: u32 = rgb(29, 86, 198);      // #1D56C6
pub const MENU_ORANGE_RULE: u32 = rgb(229, 151, 0);   // #E59700
pub const MENU_LEFT_BG: u32 = rgb(255, 255, 255);     // #FFFFFF
pub const MENU_DIVIDER: u32 = rgb(149, 189, 238);     // #95BDEE
pub const MENU_RIGHT_BG: u32 = rgb(211, 229, 250);    // #D3E5FA
pub const MENU_RIGHT_INK: u32 = rgb(10, 36, 106);     // #0A246A
pub const MENU_FOOT_HI: u32 = rgb(107, 164, 244);     // #6BA4F4
pub const MENU_FOOT_TOP: u32 = rgb(58, 130, 229);     // #3A82E5
pub const MENU_FOOT_BOT: u32 = rgb(27, 85, 196);      // #1B55C4
pub const POWER_RED: u32 = rgb(217, 59, 38);          // #D93B26
pub const POWER_AMBER: u32 = rgb(229, 151, 0);        // #E59700

// ---- Explorer Common Tasks pane ----
pub const PANE_BG_TOP: u32 = rgb(123, 162, 231);      // #7BA2E7
pub const PANE_BG_BOT: u32 = rgb(99, 117, 214);       // #6375D6
pub const PANE_EDGE: u32 = rgb(74, 108, 196);         // #4A6CC4
pub const PANE_HEAD_LEFT: u32 = rgb(255, 255, 255);   // #FFFFFF
pub const PANE_HEAD_RIGHT: u32 = rgb(198, 211, 247);  // #C6D3F7
pub const PANE_CARD: u32 = rgb(214, 223, 247);        // #D6DFF7
pub const PANE_LINK: u32 = rgb(33, 93, 198);          // #215DC6

// ---- Settings soft pale-blue sidebar ----
pub const SIDE_TOP: u32 = rgb(228, 236, 250);         // #E4ECFA
pub const SIDE_BOT: u32 = rgb(201, 218, 246);         // #C9DAF6

/// Linear two-stop vertical gradient sample at row `y` of height `h`.
pub fn gradient_row(top: u32, bot: u32, y: i32, h: i32) -> u32 {
    if h <= 1 {
        return top;
    }
    mix(top, bot, y.clamp(0, h - 1) as f32 / (h - 1) as f32)
}

/// Multi-stop Luna Blue glossy taskbar color at row `y` of height `h`.
pub fn taskbar_row_color(y: i32, h: i32) -> u32 {
    if h <= 1 {
        return TASKBAR_TOP;
    }
    let y = y.clamp(0, h - 1);
    if y == 0 {
        return TASKBAR_RIM;
    }
    let t = y as f32 / (h - 1) as f32;
    if t < 0.18 {
        mix(TASKBAR_SHEEN, TASKBAR_TOP, t / 0.18)
    } else if t < 0.85 {
        mix(TASKBAR_TOP, TASKBAR_MID, (t - 0.18) / 0.67)
    } else {
        mix(TASKBAR_BOT_HI, TASKBAR_BOT, (t - 0.85) / 0.15)
    }
}

/// Multi-stop cyan system tray gradient color at row `y` of height `h`.
pub fn tray_row_color(y: i32, h: i32) -> u32 {
    if h <= 1 {
        return TRAY_MID_HI;
    }
    let y = y.clamp(0, h - 1);
    if y == 0 {
        return mix(TRAY_TOP, rgb(255, 255, 255), 0.25);
    }
    let t = y as f32 / (h - 1) as f32;
    if t < 0.22 {
        mix(TRAY_TOP, TRAY_MID_HI, t / 0.22)
    } else if t < 0.80 {
        mix(TRAY_MID_HI, TRAY_MID_LO, (t - 0.22) / 0.58)
    } else {
        mix(TRAY_MID_LO, TRAY_BOT, (t - 0.80) / 0.20)
    }
}

/// Multi-stop Start button green gradient blended by hover (`0..1`) and press (`0..1`).
pub fn start_btn_row_color(y: i32, h: i32, hover: f32, press: f32) -> u32 {
    if h <= 1 {
        return START_NORM_CORE;
    }
    let t = y.clamp(0, h - 1) as f32 / (h - 1) as f32;
    let norm = if y <= 0 {
        START_NORM_RIM
    } else if t < 0.22 {
        mix(START_NORM_UP, START_NORM_CORE, t / 0.22)
    } else if t < 0.82 {
        mix(START_NORM_CORE, START_NORM_LOW, (t - 0.22) / 0.60)
    } else {
        mix(START_NORM_LOW, START_NORM_BOT, (t - 0.82) / 0.18)
    };
    let hov = if y <= 0 {
        START_HOVER_RIM
    } else if t < 0.25 {
        mix(START_HOVER_UP, START_HOVER_BOT, t / 0.25)
    } else {
        mix(START_HOVER_BOT, START_NORM_LOW, (t - 0.25) / 0.75)
    };
    let prs = if t < 0.35 {
        mix(START_PRESS_TOP, START_PRESS_MID, t / 0.35)
    } else {
        mix(START_PRESS_MID, START_PRESS_BOT, (t - 0.35) / 0.65)
    };
    mix(mix(norm, hov, hover.clamp(0.0, 1.0)), prs, press.clamp(0.0, 1.0))
}

/// Taskbar window button gradient color for idle, hovered, active/focused, or flashing state.
pub fn task_btn_row_color(y: i32, h: i32, active: bool, hover: f32, attention: bool) -> u32 {
    if attention {
        return gradient_row(TASK_ATT_TOP, TASK_ATT_BOT, y, h);
    }
    if active {
        return gradient_row(TASK_ACT_TOP, TASK_ACT_BOT, y, h);
    }
    let idle = gradient_row(TASK_IDLE_TOP, TASK_IDLE_BOT, y, h);
    let hov = gradient_row(TASK_HOVER_TOP, TASK_HOVER_BOT, y, h);
    mix(idle, hov, hover.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradients_handle_tiny_heights_and_boundaries() {
        assert_eq!(gradient_row(TASK_IDLE_TOP, TASK_IDLE_BOT, 0, 1), TASK_IDLE_TOP);
        assert_eq!(gradient_row(TASK_IDLE_TOP, TASK_IDLE_BOT, 0, 0), TASK_IDLE_TOP);
        assert_eq!(gradient_row(TASK_IDLE_TOP, TASK_IDLE_BOT, -5, 10), TASK_IDLE_TOP);
        assert_eq!(gradient_row(TASK_IDLE_TOP, TASK_IDLE_BOT, 99, 10), TASK_IDLE_BOT);
        assert_eq!(taskbar_row_color(0, 30), TASKBAR_RIM);
        assert_eq!(taskbar_row_color(29, 30), TASKBAR_BOT);
        assert_eq!(taskbar_row_color(0, 1), TASKBAR_TOP);
        assert_eq!(tray_row_color(29, 30), TRAY_BOT);
        assert_eq!(tray_row_color(0, 1), TRAY_MID_HI);
    }

    #[test]
    fn button_states_produce_distinct_colors() {
        let idle = task_btn_row_color(10, 24, false, 0.0, false);
        let hov = task_btn_row_color(10, 24, false, 1.0, false);
        let act = task_btn_row_color(10, 24, true, 0.0, false);
        let att = task_btn_row_color(10, 24, false, 0.0, true);
        assert_ne!(idle, hov);
        assert_ne!(idle, act);
        assert_ne!(idle, att);
        assert_ne!(act, att);

        let s_norm = start_btn_row_color(8, 30, 0.0, 0.0);
        let s_hov = start_btn_row_color(8, 30, 1.0, 0.0);
        let s_prs = start_btn_row_color(8, 30, 0.0, 1.0);
        assert_ne!(s_norm, s_hov);
        assert_ne!(s_norm, s_prs);
        assert_ne!(s_hov, s_prs);
    }
}
