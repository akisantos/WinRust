# Windows XP (Luna Blue and dark) Design System for WinRust

This fork adds `Style::WinXp` (`"winxp"`, alias `"xp"`) as a built-in WinRust visual style and sets it as the default when `%ProgramData%\WinRust\style.txt` is missing or empty.

`Style::WinXpDark` (`"winxp-dark"`, alias `"xp-dark"`) is its dark twin: the same shapes and gradients in other colours. `Style::is_winxp()` is true for both; ask `light()` when only one of them is meant.

The palette and geometry follow Microsoft's **Windows XP Luna Blue** visual style (`luna.msstyles`).

## Core Palette (`common/src/style/palette.rs`)

| Token | Hex | RGB | Role |
|---|---|---|---|
| `bg` | `#ECE9D8` | `236, 233, 216` | Dialog, toolbar, and window chrome face |
| `line` | `#ACA899` | `172, 168, 153` | Warm etched dividers and muted borders |
| `hover` | `#E3ECF8` | `227, 236, 248` | Soft Luna blue hover wash on controls |
| `active` | `#C1D2EE` | `193, 210, 238` | Pressed/selected light control fill |
| `accent` | `#316AC5` | `49, 106, 197` | Official Luna Blue selection and focus accent |
| `text` | `#000000` | `0, 0, 0` | Primary text on light surfaces |
| `dim` | `#5A5A52` | `90, 90, 82` | Secondary warm-slate text |

### Dark palette

| Token | RGB | | Token | RGB |
|---|---|---|---|---|
| `bg` | `43, 45, 51` | | `accent` | `106, 158, 240` |
| `line` | `74, 77, 87` | | `text` | `236, 238, 243` |
| `hover` | `56, 62, 76` | | `dim` | `166, 171, 183` |
| `active` | `61, 78, 112` | | | |

Every other dark colour is in `NOIR` next to `LUNA`, field by field. Tests in `common/src/style/mod.rs` keep the contrast of text on its surface at 4.4 or more in both.

## Multi-Stop Gradients & Chrome Tokens (`common/src/style/winxp/tokens.rs`)

Values below are Luna's. Read them through `winxp::cur()` (the current style) or `winxp::of(style)`, never as constants.

The taskbar is dark blue under a light window palette, so `pal()` would give black text there. Both bar painters hold `paint::bar_scope()` for the whole paint: inside it `pal()` returns `winxp::taskbar_pal(style)`.

### Window Caption & Frame
- Active caption blue: `#0055EA` (`caption_blue`)
- Outer window border: `#003CA5` (`caption_border`)
- Caption text: `#FFFFFF`
- Minimize / Maximize buttons: glossy blue `#3D89F8` -> `#1953CA`
- Close button: glossy red `#E86850` -> `#C9311A`

### Taskbar (Luna Blue Gloss)
- Height: 26 logical px along the top or bottom (24 / 32 / 22 for the small, large and very small bar size), about half of the other styles' 48: `low_bar()`. App icons are 16 px and the clock is one line, the time
- Top rim (`y = 0`): `#3168D5`
- Upper glossy sheen (`0..18%`): `#4993E6` -> `#245DDA`
- Body (`18%..85%`): `#245DDA` -> `#1F53C9`
- Bottom bevel (`85%..100%`): `#1941A5` -> `#15368C`
- Taskbar & tray ink: `#FFFFFF` primary, `#D4E8FF` secondary/minimized

### Start Button (Flush-Left Green Pill)
- Normal: top rim `#92D478`, upper `#5BB950`, core `#3C9F36` -> `#2B8425`, bottom `#1E6B1A`, border `#1D5A1B`
- Hover: bright lime `#B7EE9C` / `#69CE5C` -> `#3DB037`
- Pressed: sunken dark green `#185014` / `#236E1E` -> `#2E8B28`
- Icon: four-color XP flag (`#F1511B`, `#80CC28`, `#00ADEF`, `#FBBC09`)
- Label: bold italic Trebuchet MS, localized `start`; the pill is 94 logical px wide, wider when the word needs it, in `#FFFFFF` with 1px `#195216` drop shadow

### Taskbar Window Buttons
- Idle open: raised blue `#3D83F0` -> `#2E6DE0`, highlight `#63A0F8`, border `#1C4EA8`
- Hover: `#5397FA` -> `#3A7FF0`
- Active/focused: sunken deep navy `#1642A8` -> `#1E52BF`, dark top-left inner border `#0E2E7A`
- Attention/flashing: classic XP orange `#F78C26` -> `#E56B0F`

### System Tray / Notification Area
- Left separator groove: `#095BC9` + `#19B9F3`
- Vertical cyan gradient: `#16A3F1` -> `#1290E9` -> `#0F82E2` -> `#0B6AC9`

### Two-Column Start Menu
- Outer frame: 2px `#0E4FC4` border
- User header (58 logical px): `#1B64D6` -> `#3D88E6` -> `#1D56C6`, framed 42px avatar square, white username, `#E59700` orange accent line
- Left column: `#FFFFFF` background, `#000000` text, `#316AC5` selection with `#FFFFFF` text
- Column divider: `#95BDEE`
- Right column: `#D3E5FA` ice-blue background, `#0A246A` navy links, `#316AC5` hover with `#FFFFFF` text
- Footer (44 logical px): `#3A82E5` -> `#1B55C4` with `#6BA4F4` top highlight and `#D93B26` red Turn Off badge; shut down and its confirmation are drawn and clicked here

### Controls, Inputs & Explorer Task Pane
- Button finish (`common/src/style/classic.rs`): `#FFFFFF` top gloss, `#E3DFCE` bottom shade, `#7F9DB9` border (`#003C74` hovered/active), `#F8B330` warm orange inner hover glow, `#D6D0BE` pressed fill
- Input border: `#7F9DB9` (focus `#316AC5`)
- Active tab stripe: `#E68B2C` with `#FFC73C` highlight
- Explorer Common Tasks pane: `#7BA2E7` -> `#6375D6` backdrop, `#FFFFFF` -> `#C6D3F7` section headers, `#D6DFF7` card body, `#215DC6` link text

## Typography
- Primary UI face: `Tahoma` (falls back to system sans if missing)
- Title/header accent face: `Trebuchet MS` (falls back to `ui_face()`)

## Corners
- Small rounded buttons/inputs: 3–5px corner radius
- Windows, Start menu top corners, and tabs: 6–8px corner radius
- Both styles respect the user's global corner override (`corners.txt`).

## Code Mapping
- `common/src/style/winxp/tokens.rs` — `Tokens` with `LUNA` and `NOIR`
- `common/src/style/winxp/mod.rs` — `cur()`, `of()`, `taskbar_pal()` and pure multi-stop gradient helpers
- `common/src/style/mod.rs` — `Style::WinXp`, `Style::WinXpDark`, `Style::DEFAULT`, `parse()`, `light()`, `is_winxp()`
- `common/src/style/palette.rs` — the two rows of `PALS` (same order as `ALL`) and `scope()`
- `common/src/style/classic.rs` — Luna button/hairline finish in `finish()`
- `common/src/style/fonts.rs` — `Tahoma` UI face and `xp_title_face()`
- `common/src/style/bar.rs` — left alignment and flush-left Start defaults
- `common/src/icons.rs` — icon resource look mapping
- `plugins/topbar/src/paint/winxp.rs` — taskbar, Start button, window button, and cyan tray painters
- `plugins/topbar/src/fly/draw/win7/winxp.rs` — two-column XP Luna Start menu painter
- `plugins/rust-explorer/src/ui/winxp.rs` — toolbar, orange active tab, address bar, and Common Tasks pane
- `plugins/rust-settings/src/{glass/back.rs,chrome.rs,look.rs}` — XP backdrop, glossy red/blue caption buttons, gallery card
- `plugins/rtaskmgr-win32/`, `plugins/wintools/`, `plugins/view-bar-spotify/` — consistent Luna palette and `Tahoma`
