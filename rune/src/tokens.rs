//! Design tokens from Radius's `DESIGN.md`, `packages/brand/src/tokens.ts` and the shell CSS
//! (`radius/src/renderer/shared/styles/browser-shell.css`).
//!
//! Brand colours stay narrow (DESIGN.md: "Keep Sky as an accent"); product chrome uses the
//! neutral shell values so a future user theme can own it.

use rune::Color;
use rune::color::hex;
use rune::tok::{Family, TextStyle};

fn c(s: &str) -> Color {
    hex(s).unwrap_or(Color { r: 1.0, g: 0.0, b: 1.0, a: 1.0 })
}

/// Brand palette (`radiusBrand` in `@inspector/brand`).
pub mod brand {
    pub const WHITE: &str = "#FFFFFF";
    pub const CREAM: &str = "#FCFCF3";
    pub const DEEP_NIGHT: &str = "#191915";
    pub const DIRT: &str = "#1E1D19";
    pub const CHARCOAL: &str = "#22201A";
    pub const FOREST: &str = "#5F5B3E";
    pub const SAND: &str = "#C0AA88";
    pub const SKY: &str = "#456D9A";
}

/// Space colours (`radius/src/shared/profiles/palette.ts`).
pub const SPACE_COLORS: [(&str, &str); 8] = [
    ("graphite", "#54545C"),
    ("green", "#7BD3A0"),
    ("blue", "#7DAFEF"),
    ("purple", "#AC97E8"),
    ("amber", "#ECC668"),
    ("pink", "#E89BC0"),
    ("crimson", "#DC8E92"),
    ("orange", "#EC9A7C"),
];

pub fn space_color(id: &str) -> Color {
    let found = SPACE_COLORS.iter().find(|(name, _)| *name == id);
    c(found.map_or(SPACE_COLORS[0].1, |(_, h)| h))
}

/// Shell metrics in points.
pub mod size {
    pub const SIDEBAR_W: f32 = 220.0;
    pub const TITLEBAR_H: f32 = 40.0;
    pub const TRAFFIC_LIGHT_INSET: f32 = 72.0;
    pub const ROW_H: f32 = 34.0;
    pub const ROW_GAP: f32 = 4.0;
    pub const GROUP_RADIUS: f32 = 12.0;
    pub const PINNED_H: f32 = 40.0;
    pub const PINNED_RADIUS: f32 = 11.0;
    pub const PINNED_GAP: f32 = 6.0;
    pub const TAB_MAX_W: f32 = 180.0;
    pub const TAB_MIN_W: f32 = 28.0;
    pub const TAB_GAP: f32 = 4.0;
    pub const TAB_ADD_W: f32 = 44.0;
    pub const PANE_RADIUS: f32 = 6.0;
    pub const PANE_GAP: f32 = 6.0;
    pub const CELL_BAR_H: f32 = 34.0;
}

/// Type roles: DM Sans for product UI, DM Mono for metadata (DESIGN.md, Typography).
pub mod type_ {
    use super::{Family, TextStyle};
    pub const SANS: Family = Family::Named("DM Sans");
    pub const MONO: Family = Family::Named("DM Mono");
    pub const TITLE: TextStyle = TextStyle::new(13.0, 500.0).family(SANS);
    pub const BODY: TextStyle = TextStyle::new(13.0, 400.0).family(SANS);
    pub const ROW: TextStyle = TextStyle::new(13.0, 400.0).family(SANS);
    pub const ROW_ACTIVE: TextStyle = TextStyle::new(13.0, 500.0).family(SANS);
    pub const HINT: TextStyle = TextStyle::new(11.0, 400.0).family(SANS);
    pub const SECTION: TextStyle = TextStyle::new(11.0, 500.0).family(MONO);
    pub const CODE: TextStyle = TextStyle::new(12.0, 400.0).family(MONO);
    pub const HEADING: TextStyle = TextStyle::new(22.0, 600.0).family(SANS);
    pub const DISPLAY: TextStyle = TextStyle::new(30.0, 300.0).family(SANS);
}

/// Resolved colours for one appearance.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: bool,
    pub chrome: Color,
    pub pane: Color,
    pub pane_solid: Color,
    pub address: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub muted: Color,
    pub disabled: Color,
    pub border_subtle: Color,
    pub border: Color,
    pub border_strong: Color,
    pub hover: Color,
    pub press: Color,
    pub tab_active: Color,
    pub group: Color,
    pub accent: Color,
    pub terminal_bg: Color,
    pub terminal_text: Color,
    pub added: Color,
    pub removed: Color,
    pub cream: Color,
    pub sand: Color,
    pub forest: Color,
}

pub fn theme(dark: bool) -> Theme {
    let ink = |r: f32, a: f32| {
        let v = c(&format!("#{0:02X}{0:02X}{0:02X}", r as u8));
        v.alpha(a)
    };
    let slate = c("#0F172A");
    if dark {
        Theme {
            dark,
            chrome: c("#161618"),
            pane: c("#262626"),
            pane_solid: c("#0F0F0F"),
            address: c("#1E1E22"),
            text: ink(245.0, 1.0),
            text_secondary: ink(212.0, 1.0),
            muted: ink(163.0, 1.0),
            disabled: ink(82.0, 1.0),
            border_subtle: Color::WHITE.alpha(0.06),
            border: Color::WHITE.alpha(0.10),
            border_strong: Color::WHITE.alpha(0.16),
            hover: Color::WHITE.alpha(0.08),
            press: Color::WHITE.alpha(0.12),
            tab_active: Color::WHITE.alpha(0.10),
            group: Color::WHITE.alpha(0.04),
            accent: c("#7DA3CF"),
            terminal_bg: c(brand::DIRT),
            terminal_text: c("#E8E6DA"),
            added: c("#0EA54F"),
            removed: c("#D93036"),
            cream: c(brand::CHARCOAL),
            sand: c(brand::SAND),
            forest: c(brand::FOREST),
        }
    } else {
        Theme {
            dark,
            chrome: c("#EDEDEB"),
            pane: c(brand::WHITE),
            pane_solid: c("#FCFCFB"),
            address: c("#FCFCFB"),
            text: ink(23.0, 1.0),
            text_secondary: ink(64.0, 1.0),
            muted: ink(115.0, 1.0),
            disabled: ink(163.0, 1.0),
            border_subtle: slate.alpha(0.08),
            border: slate.alpha(0.12),
            border_strong: slate.alpha(0.18),
            hover: slate.alpha(0.05),
            press: slate.alpha(0.09),
            tab_active: Color::WHITE.alpha(0.6),
            group: Color::WHITE.alpha(0.35),
            accent: c(brand::SKY),
            terminal_bg: c(brand::DEEP_NIGHT),
            terminal_text: c("#E8E6DA"),
            added: c("#0EA54F"),
            removed: c("#D93036"),
            cream: c(brand::CREAM),
            sand: c(brand::SAND),
            forest: c(brand::FOREST),
        }
    }
}

/// DM Sans and DM Mono from `packages/brand/src/fonts` (OFL), read in place so the brand
/// package stays the one source.
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../../packages/brand/src/fonts/dm-sans/dm-sans-300.ttf"),
    include_bytes!("../../packages/brand/src/fonts/dm-sans/dm-sans-400.ttf"),
    include_bytes!("../../packages/brand/src/fonts/dm-sans/dm-sans-500.ttf"),
    include_bytes!("../../packages/brand/src/fonts/dm-sans/dm-sans-600.ttf"),
    include_bytes!("../../packages/brand/src/fonts/dm-mono/dm-mono-400.ttf"),
    include_bytes!("../../packages/brand/src/fonts/dm-mono/dm-mono-500.ttf"),
];

pub const FAMILIES: (&str, &str) = ("DM Sans", "DM Mono");
