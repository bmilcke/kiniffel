use crate::highscores::{self, HighscoreEntry, HighscoreKind, TOP_N};
use crate::i18n::{fmt1, t, Lang};
use crate::rules::{format_par_delta, Category, Player, PlayerKind, UPPER_BONUS_THRESHOLD};
use macroquad::prelude::*;

pub struct Fonts {
    pub regular: Option<Font>,
    pub bold: Option<Font>,
}

impl Fonts {
    pub fn load() -> Self {
        // Eingebackene Schrift (DejaVu Sans, mit Umlauten ä ö ü Ä Ö Ü ß) –
        // funktioniert auf macOS, Windows UND Linux, unabhängig von Systemschriften.
        let bundled_regular: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");
        let bundled_bold: &[u8] = include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf");

        let regular = load_ttf_font_from_bytes(bundled_regular).ok().or_else(|| {
            let regular_candidates = [
                "/System/Library/Fonts/Supplemental/Arial.ttf",
                "/System/Library/Fonts/Supplemental/Trebuchet MS.ttf",
                "/System/Library/Fonts/Supplemental/Verdana.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/TTF/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
                "/usr/share/fonts/TTF/LiberationSans-Regular.ttf",
                "C:\\Windows\\Fonts\\segoeui.ttf",
                "C:\\Windows\\Fonts\\arial.ttf",
            ];
            load_first_font(&regular_candidates)
        });

        let bold = load_ttf_font_from_bytes(bundled_bold)
            .ok()
            .or_else(|| {
                let bold_candidates = [
                    "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
                    "/System/Library/Fonts/Supplemental/Trebuchet MS Bold.ttf",
                    "/System/Library/Fonts/Supplemental/Verdana Bold.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
                    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
                    "/usr/share/fonts/TTF/LiberationSans-Bold.ttf",
                    "C:\\Windows\\Fonts\\segoeuib.ttf",
                    "C:\\Windows\\Fonts\\arialbd.ttf",
                ];
                load_first_font(&bold_candidates)
            })
            .or_else(|| regular.clone());

        Self { regular, bold }
    }

    pub fn has_unicode(&self) -> bool {
        self.regular.is_some()
    }

    fn sanitize<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        if self.has_unicode() {
            std::borrow::Cow::Borrowed(text)
        } else {
            let s = text
                .replace('ä', "ae")
                .replace('ö', "oe")
                .replace('ü', "ue")
                .replace('Ä', "Ae")
                .replace('Ö', "Oe")
                .replace('Ü', "Ue")
                .replace('ß', "ss")
                .replace('±', "+/-")
                .replace('·', "-")
                .replace('—', "-")
                .replace('–', "-")
                .replace('−', "-")
                .replace('…', "...");
            std::borrow::Cow::Owned(s)
        }
    }

    pub fn draw(&self, text: &str, x: f32, y: f32, size: f32, color: Color, bold: bool) {
        let clean = self.sanitize(text);
        let font = if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        };
        draw_text_ex(
            &clean,
            x.round(),
            y.round(),
            TextParams {
                font,
                font_size: size.round() as u16,
                font_scale: 1.0,
                color,
                ..Default::default()
            },
        );
    }

    pub fn measure(&self, text: &str, size: f32, bold: bool) -> TextDimensions {
        let clean = self.sanitize(text);
        let font = if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        };
        measure_text(&clean, font, size.round() as u16, 1.0)
    }

    /// Largest font size (down to `min_size`) that keeps `text` inside `max_width`.
    pub fn fitted_size(
        &self,
        text: &str,
        max_width: f32,
        preferred: f32,
        min_size: f32,
        bold: bool,
    ) -> f32 {
        let mut size = preferred.max(min_size);
        while size > min_size && self.measure(text, size, bold).width > max_width {
            size -= 0.5;
        }
        size.max(min_size)
    }

    pub fn draw_fitted(
        &self,
        text: &str,
        x: f32,
        y: f32,
        max_width: f32,
        size: f32,
        min_size: f32,
        color: Color,
        bold: bool,
    ) {
        let fitted = self.fitted_size(text, max_width, size, min_size, bold);
        self.draw(text, x, y, fitted, color, bold);
    }

    pub fn draw_centered_fitted(
        &self,
        text: &str,
        cx: f32,
        cy: f32,
        max_width: f32,
        size: f32,
        min_size: f32,
        color: Color,
        bold: bool,
    ) {
        let fitted = self.fitted_size(text, max_width, size, min_size, bold);
        let m = self.measure(text, fitted, bold);
        self.draw(
            text,
            cx - m.width * 0.5,
            cy + m.offset_y * 0.42,
            fitted,
            color,
            bold,
        );
    }

    pub fn draw_centered(&self, text: &str, cx: f32, cy: f32, size: f32, color: Color, bold: bool) {
        let m = self.measure(text, size, bold);
        self.draw(
            text,
            cx - m.width * 0.5,
            cy + m.offset_y * 0.42,
            size,
            color,
            bold,
        );
    }

    pub fn draw_right(&self, text: &str, rx: f32, cy: f32, size: f32, color: Color, bold: bool) {
        let m = self.measure(text, size, bold);
        self.draw(
            text,
            rx - m.width,
            cy + m.offset_y * 0.42,
            size,
            color,
            bold,
        );
    }
}

fn load_first_font(paths: &[&str]) -> Option<Font> {
    for &p in paths {
        if let Ok(bytes) = std::fs::read(p) {
            if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
                return Some(font);
            }
        }
    }
    None
}

pub const PLAYER_COLORS: [Color; 4] = [
    Color::new(0.15, 0.48, 0.78, 1.0), // Royal Blue
    Color::new(0.80, 0.27, 0.24, 1.0), // Crimson
    Color::new(0.16, 0.60, 0.36, 1.0), // Emerald
    Color::new(0.76, 0.47, 0.12, 1.0), // Warm Amber
];

pub fn draw_smooth_ellipse(cx: f32, cy: f32, rx: f32, ry: f32, color: Color) {
    if rx <= 0.0 || ry <= 0.0 || color.a <= 0.0 {
        return;
    }
    const SEGS: usize = 48;
    let center = vec2(cx, cy);
    let mut prev = vec2(cx + rx, cy);
    for i in 1..=SEGS {
        let a = (i as f32) * (2.0 * std::f32::consts::PI / (SEGS as f32));
        let curr = vec2(cx + a.cos() * rx, cy + a.sin() * ry);
        draw_triangle(center, prev, curr, color);
        prev = curr;
    }
}

pub fn draw_rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.0 {
        return;
    }
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r <= 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }

    const SEGS: usize = 8;
    const VERTS: usize = 4 * (SEGS + 1);
    let mut pts = [Vec2::ZERO; VERTS];
    let corners = [
        (
            x + r,
            y + r,
            std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
        ),
        (
            x + w - r,
            y + r,
            1.5 * std::f32::consts::PI,
            2.0 * std::f32::consts::PI,
        ),
        (x + w - r, y + h - r, 0.0, 0.5 * std::f32::consts::PI),
        (
            x + r,
            y + h - r,
            0.5 * std::f32::consts::PI,
            std::f32::consts::PI,
        ),
    ];
    let mut idx = 0;
    for (cx, cy, a0, a1) in corners {
        for i in 0..=SEGS {
            let a = a0 + (a1 - a0) * (i as f32 / SEGS as f32);
            pts[idx] = vec2(cx + a.cos() * r, cy + a.sin() * r);
            idx += 1;
        }
    }

    let center = vec2(x + w * 0.5, y + h * 0.5);
    for i in 0..VERTS {
        let next = (i + 1) % VERTS;
        draw_triangle(center, pts[i], pts[next], color);
    }
}

pub fn draw_top_rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.0 {
        return;
    }
    let r = r.min(w * 0.5).min(h).max(0.0);
    if r <= 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }

    const SEGS: usize = 8;
    const VERTS: usize = 2 * (SEGS + 1) + 2;
    let mut pts = [Vec2::ZERO; VERTS];
    let top_corners = [
        (
            x + r,
            y + r,
            std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
        ),
        (
            x + w - r,
            y + r,
            1.5 * std::f32::consts::PI,
            2.0 * std::f32::consts::PI,
        ),
    ];
    let mut idx = 0;
    for (cx, cy, a0, a1) in top_corners {
        for i in 0..=SEGS {
            let a = a0 + (a1 - a0) * (i as f32 / SEGS as f32);
            pts[idx] = vec2(cx + a.cos() * r, cy + a.sin() * r);
            idx += 1;
        }
    }
    pts[idx] = vec2(x + w, y + h);
    pts[idx + 1] = vec2(x, y + h);

    let center = vec2(x + w * 0.5, y + h * 0.5);
    for i in 0..VERTS {
        let next = (i + 1) % VERTS;
        draw_triangle(center, pts[i], pts[next], color);
    }
}

pub fn draw_rounded_rect_lines(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    thickness: f32,
    color: Color,
) {
    if w <= 0.0 || h <= 0.0 || thickness <= 0.0 || color.a <= 0.0 {
        return;
    }
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r <= 0.5 {
        draw_rectangle_lines(x, y, w, h, thickness, color);
        return;
    }

    const SEGS: usize = 8;
    const VERTS: usize = 4 * (SEGS + 1);
    let half_t = thickness * 0.5;
    let r_out = r + half_t;
    let r_in = (r - half_t).max(0.0);

    let mut outer = [Vec2::ZERO; VERTS];
    let mut inner = [Vec2::ZERO; VERTS];
    let corners = [
        (
            x + r,
            y + r,
            std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
        ),
        (
            x + w - r,
            y + r,
            1.5 * std::f32::consts::PI,
            2.0 * std::f32::consts::PI,
        ),
        (x + w - r, y + h - r, 0.0, 0.5 * std::f32::consts::PI),
        (
            x + r,
            y + h - r,
            0.5 * std::f32::consts::PI,
            std::f32::consts::PI,
        ),
    ];
    let mut idx = 0;
    for (cx, cy, a0, a1) in corners {
        for i in 0..=SEGS {
            let a = a0 + (a1 - a0) * (i as f32 / SEGS as f32);
            let nx = a.cos();
            let ny = a.sin();
            outer[idx] = vec2(cx + nx * r_out, cy + ny * r_out);
            inner[idx] = vec2(cx + nx * r_in, cy + ny * r_in);
            idx += 1;
        }
    }

    for i in 0..VERTS {
        let next = (i + 1) % VERTS;
        draw_triangle(outer[i], outer[next], inner[next], color);
        draw_triangle(outer[i], inner[next], inner[i], color);
    }
}

/// Small procedural flag (no external artwork): German tricolour.
pub fn draw_flag_german(x: f32, y: f32, w: f32, h: f32) {
    let h3 = h / 3.0;
    draw_rectangle(x, y, w, h3, Color::new(0.05, 0.05, 0.05, 1.0)); // black
    draw_rectangle(x, y + h3, w, h3, Color::new(0.82, 0.10, 0.14, 1.0)); // red
    draw_rectangle(x, y + h3 * 2.0, w, h3, Color::new(0.98, 0.75, 0.10, 1.0)); // gold
}

/// Small procedural flag (no external artwork): simplified Union Jack for English.
pub fn draw_flag_english(x: f32, y: f32, w: f32, h: f32) {
    let blue = Color::new(0.0, 0.13, 0.40, 1.0);
    let red = Color::new(0.80, 0.06, 0.13, 1.0);
    draw_rectangle(x, y, w, h, blue);
    let wd = (h * 0.30).max(1.5); // white diagonal thickness
    let rd = (h * 0.15).max(1.0); // red diagonal thickness
                                  // white saltire
    draw_line(x, y, x + w, y + h, wd, WHITE);
    draw_line(x + w, y, x, y + h, wd, WHITE);
    // white cross of St George + St Andrew combined centre
    let wv = (w * 0.24).max(1.5);
    let wh = (h * 0.34).max(1.5);
    draw_rectangle(x + w * 0.5 - wv * 0.5, y, wv, h, WHITE);
    draw_rectangle(x, y + h * 0.5 - wh * 0.5, w, wh, WHITE);
    // red saltire (thinner, keeps white fimbriation)
    draw_line(x, y, x + w, y + h, rd, red);
    draw_line(x + w, y, x, y + h, rd, red);
    // red cross
    let rv = (w * 0.12).max(1.0);
    let rh = (h * 0.17).max(1.0);
    draw_rectangle(x + w * 0.5 - rv * 0.5, y, rv, h, red);
    draw_rectangle(x, y + h * 0.5 - rh * 0.5, w, rh, red);
}

/// Small procedural flag: French vertical tricolour.
pub fn draw_flag_french(x: f32, y: f32, w: f32, h: f32) {
    let third = w / 3.0;
    draw_rectangle(x, y, third, h, Color::new(0.10, 0.25, 0.60, 1.0)); // blue
    draw_rectangle(x + third, y, third, h, Color::new(0.97, 0.97, 0.95, 1.0)); // white
    draw_rectangle(
        x + third * 2.0,
        y,
        third,
        h,
        Color::new(0.82, 0.10, 0.14, 1.0),
    ); // red
}

/// Small procedural flag: Italian vertical tricolour.
pub fn draw_flag_italian(x: f32, y: f32, w: f32, h: f32) {
    let third = w / 3.0;
    draw_rectangle(x, y, third, h, Color::new(0.10, 0.52, 0.22, 1.0)); // green
    draw_rectangle(x + third, y, third, h, Color::new(0.97, 0.97, 0.95, 1.0)); // white
    draw_rectangle(
        x + third * 2.0,
        y,
        third,
        h,
        Color::new(0.82, 0.10, 0.14, 1.0),
    ); // red
}

/// Small procedural flag: Dutch horizontal tricolour.
pub fn draw_flag_dutch(x: f32, y: f32, w: f32, h: f32) {
    let third = h / 3.0;
    draw_rectangle(x, y, w, third, Color::new(0.80, 0.10, 0.14, 1.0)); // red
    draw_rectangle(x, y + third, w, third, Color::new(0.97, 0.97, 0.95, 1.0)); // white
    draw_rectangle(
        x,
        y + third * 2.0,
        w,
        third,
        Color::new(0.10, 0.25, 0.55, 1.0),
    ); // blue
}

/// Small procedural flag: Spanish red-yellow-red bands.
pub fn draw_flag_spanish(x: f32, y: f32, w: f32, h: f32) {
    let q = h * 0.25;
    draw_rectangle(x, y, w, q, Color::new(0.78, 0.10, 0.14, 1.0)); // red
    draw_rectangle(x, y + q, w, h - q * 2.0, Color::new(0.98, 0.78, 0.16, 1.0)); // yellow
    draw_rectangle(x, y + h - q, w, q, Color::new(0.78, 0.10, 0.14, 1.0)); // red
                                                                           // simplified emblem hint
    draw_rectangle(
        x + w * 0.22,
        y + h * 0.40,
        w * 0.10,
        h * 0.22,
        Color::new(0.72, 0.42, 0.12, 0.85),
    );
}

/// Small procedural flag: Portuguese green/red with a simplified armillary sphere.
pub fn draw_flag_portuguese(x: f32, y: f32, w: f32, h: f32) {
    let split = w * 0.40;
    draw_rectangle(x, y, w, h, Color::new(0.78, 0.10, 0.14, 1.0)); // red
    draw_rectangle(x, y, split, h, Color::new(0.10, 0.52, 0.22, 1.0)); // green
    let cx = x + split;
    let cy = y + h * 0.5;
    let r = (h * 0.30).max(2.0);
    draw_circle(cx, cy, r, Color::new(0.98, 0.78, 0.16, 1.0));
    draw_circle(cx, cy, r * 0.55, Color::new(0.78, 0.10, 0.14, 1.0));
    draw_circle(cx, cy, r * 0.28, Color::new(0.97, 0.97, 0.95, 1.0));
}

pub fn draw_lang_flag(lang: Lang, x: f32, y: f32, w: f32, h: f32) {
    match lang {
        Lang::De => draw_flag_german(x, y, w, h),
        Lang::En => draw_flag_english(x, y, w, h),
        Lang::Fr => draw_flag_french(x, y, w, h),
        Lang::Nl => draw_flag_dutch(x, y, w, h),
        Lang::Es => draw_flag_spanish(x, y, w, h),
        Lang::Pt => draw_flag_portuguese(x, y, w, h),
        Lang::It => draw_flag_italian(x, y, w, h),
    }
}

fn draw_ellipse_outline(cx: f32, cy: f32, rx: f32, ry: f32, thickness: f32, color: Color) {
    const SEGS: usize = 28;
    let mut prev = vec2(cx + rx, cy);
    for i in 1..=SEGS {
        let a = (i as f32) * (2.0 * std::f32::consts::PI / SEGS as f32);
        let curr = vec2(cx + a.cos() * rx, cy + a.sin() * ry);
        draw_line(prev.x, prev.y, curr.x, curr.y, thickness, color);
        prev = curr;
    }
}

/// Procedural globe glyph for the language button.
fn draw_globe_icon(cx: f32, cy: f32, r: f32, color: Color) {
    draw_circle_lines(cx, cy, r, 1.4, color);
    draw_line(cx - r, cy, cx + r, cy, 1.1, color);
    for factor in [-0.55f32, 0.55] {
        let half_w = r * (1.0 - factor * factor).sqrt();
        let y = cy + r * factor;
        draw_line(cx - half_w, y, cx + half_w, y, 1.0, color);
    }
    draw_ellipse_outline(cx, cy, r * 0.46, r, 1.1, color);
}

pub const LANG_BTN_W: f32 = 54.0;
pub const LANG_BTN_H: f32 = 30.0;

/// Compact globe button showing the active language code. Returns `true` when clicked.
pub fn draw_lang_button(
    fonts: &Fonts,
    rect: Rect,
    lang: Lang,
    mouse: Vec2,
    mouse_clicked: bool,
    open: bool,
) -> bool {
    let hovered = rect_contains(rect, mouse);
    let bg = if open {
        Color::new(0.30, 0.40, 0.36, 1.0)
    } else if hovered {
        Color::new(0.32, 0.40, 0.37, 1.0)
    } else {
        Color::new(0.24, 0.30, 0.28, 1.0)
    };
    draw_rounded_rect(rect.x, rect.y, rect.w, rect.h, 7.0, bg);
    let border = if open {
        Color::new(0.98, 0.78, 0.22, 1.0)
    } else {
        Color::new(1.0, 1.0, 1.0, 0.16)
    };
    draw_rounded_rect_lines(rect.x, rect.y, rect.w, rect.h, 7.0, 1.2, border);

    let fg = Color::new(0.96, 0.94, 0.82, 1.0);
    draw_globe_icon(rect.x + 16.0, rect.y + rect.h * 0.5, 7.2, fg);
    fonts.draw_centered(
        lang.code_upper(),
        rect.x + 37.0,
        rect.y + rect.h * 0.5,
        11.0,
        fg,
        true,
    );

    hovered && mouse_clicked
}

pub enum LangDialogAction {
    None,
    Close,
    Select(Lang),
}

/// Centered dialog listing all supported UI languages.
pub fn draw_language_dialog(
    fonts: &Fonts,
    sw: f32,
    sh: f32,
    current: Lang,
    lang: Lang,
    mouse: Vec2,
    mouse_clicked: bool,
) -> LangDialogAction {
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.05, 0.04, 0.66));

    let w = 420.0f32.min(sw - 40.0);
    let h = 520.0f32.min(sh - 40.0);
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;
    let panel = Rect::new(x, y, w, h);

    draw_rounded_rect(
        x + 4.0,
        y + 6.0,
        w,
        h,
        18.0,
        Color::new(0.0, 0.0, 0.0, 0.45),
    );
    draw_rounded_rect(x, y, w, h, 18.0, Color::new(0.97, 0.95, 0.90, 1.0));
    draw_rounded_rect_lines(x, y, w, h, 18.0, 2.0, Color::new(0.76, 0.63, 0.34, 0.85));
    draw_top_rounded_rect(x, y, w, 56.0, 18.0, Color::new(0.10, 0.35, 0.23, 1.0));

    fonts.draw(
        t(lang, "language_title"),
        x + 24.0,
        y + 35.0,
        20.0,
        Color::new(0.98, 0.88, 0.54, 1.0),
        true,
    );
    fonts.draw_fitted(
        t(lang, "language_hint"),
        x + 24.0,
        y + 78.0,
        w - 48.0,
        12.5,
        9.0,
        Color::new(0.36, 0.40, 0.38, 1.0),
        false,
    );

    let mut action = LangDialogAction::None;
    let row_x = x + 24.0;
    let row_w = w - 48.0;
    let row_h = 45.0;
    let gap = 7.0;
    let mut ry = y + 94.0;

    for this_lang in Lang::ALL {
        let row = Rect::new(row_x, ry, row_w, row_h);
        let hovered = rect_contains(row, mouse);
        let selected = this_lang == current;
        let bg = if selected {
            Color::new(0.99, 0.94, 0.74, 1.0)
        } else if hovered {
            Color::new(0.94, 0.92, 0.86, 1.0)
        } else {
            Color::new(0.92, 0.90, 0.84, 1.0)
        };
        draw_rounded_rect(row.x, row.y, row.w, row.h, 9.0, bg);
        draw_rounded_rect_lines(
            row.x,
            row.y,
            row.w,
            row.h,
            9.0,
            if selected { 1.8 } else { 1.0 },
            if selected {
                Color::new(0.88, 0.68, 0.20, 1.0)
            } else {
                Color::new(0.72, 0.68, 0.60, 0.8)
            },
        );

        draw_lang_flag(
            this_lang,
            row.x + 14.0,
            row.y + (row_h - 18.0) * 0.5,
            30.0,
            18.0,
        );
        fonts.draw(
            this_lang.self_name(),
            row.x + 58.0,
            row.y + 28.0,
            16.0,
            Color::new(0.14, 0.16, 0.20, 1.0),
            selected,
        );
        fonts.draw_right(
            this_lang.code_upper(),
            row.x + row.w - 34.0,
            row.y + row_h * 0.5,
            11.5,
            Color::new(0.38, 0.40, 0.38, 1.0),
            true,
        );

        if selected {
            // small check mark
            let cx = row.x + row.w - 19.0;
            let cy = row.y + row_h * 0.5;
            draw_line(
                cx - 5.0,
                cy,
                cx - 1.0,
                cy + 4.0,
                2.0,
                Color::new(0.16, 0.52, 0.30, 1.0),
            );
            draw_line(
                cx - 1.0,
                cy + 4.0,
                cx + 5.0,
                cy - 5.0,
                2.0,
                Color::new(0.16, 0.52, 0.30, 1.0),
            );
        }

        if hovered && mouse_clicked {
            action = LangDialogAction::Select(this_lang);
        }
        ry += row_h + gap;
    }

    let close_btn = Rect::new(x + (w - 170.0) * 0.5, y + h - 56.0, 170.0, 40.0);
    if draw_button(
        fonts,
        close_btn,
        t(lang, "rules_close"),
        15.0,
        Color::new(0.12, 0.48, 0.29, 1.0),
        Color::new(0.16, 0.58, 0.35, 1.0),
        WHITE,
        true,
        mouse,
    ) && mouse_clicked
    {
        action = LangDialogAction::Close;
    }

    if mouse_clicked && !rect_contains(panel, mouse) {
        action = LangDialogAction::Close;
    }

    action
}

pub fn rect_contains(r: Rect, pt: Vec2) -> bool {
    pt.x >= r.x && pt.x <= r.x + r.w && pt.y >= r.y && pt.y <= r.y + r.h
}

pub fn draw_button(
    fonts: &Fonts,
    rect: Rect,
    label: &str,
    font_size: f32,
    bg: Color,
    hover_bg: Color,
    text_color: Color,
    enabled: bool,
    mouse: Vec2,
) -> bool {
    let hovered = enabled && rect_contains(rect, mouse);
    let fill = if !enabled {
        Color::new(
            bg.r * 0.55 + 0.12,
            bg.g * 0.55 + 0.12,
            bg.b * 0.55 + 0.12,
            0.65,
        )
    } else if hovered {
        hover_bg
    } else {
        bg
    };

    // Subtle drop shadow
    draw_rounded_rect(
        rect.x,
        rect.y + 3.0,
        rect.w,
        rect.h,
        10.0,
        Color::new(0.0, 0.0, 0.0, if enabled { 0.28 } else { 0.12 }),
    );
    draw_rounded_rect(rect.x, rect.y, rect.w, rect.h, 10.0, fill);
    draw_rounded_rect_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        10.0,
        1.5,
        Color::new(1.0, 1.0, 1.0, if hovered { 0.35 } else { 0.16 }),
    );

    let tc = if enabled {
        text_color
    } else {
        Color::new(text_color.r, text_color.g, text_color.b, 0.55)
    };
    fonts.draw_centered_fitted(
        label,
        rect.x + rect.w * 0.5,
        rect.y + rect.h * 0.5,
        rect.w - 16.0,
        font_size,
        9.0,
        tc,
        true,
    );
    hovered
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub screen_w: f32,
    pub screen_h: f32,
    pub left_panel: Rect,
    pub felt_rect: Rect,
    pub hold_rail: Rect,
    pub roll_button: Rect,
    pub new_game_btn: Rect,
    pub highscores_btn: Rect,
    pub rules_btn: Rect,
    pub lang_switch: Rect,
    pub scorecard_rect: Rect,
    pub dice_size: f32,
}

impl Layout {
    pub fn compute(sw: f32, sh: f32) -> Self {
        let pad = 16.0;
        let gap = 16.0;
        let left_w = ((sw - pad * 2.0 - gap) * 0.515).clamp(420.0, 740.0);
        let right_w = (sw - pad * 2.0 - gap - left_w).max(380.0);

        let left_panel = Rect::new(pad, pad, left_w, sh - pad * 2.0);
        let scorecard_rect = Rect::new(pad + left_w + gap, pad, right_w, sh - pad * 2.0);

        // Top utility buttons inside left panel header
        let btn_h = 30.0;
        // reserve room on the right for the compact globe language button
        let lang_w = LANG_BTN_W + 8.0;
        let rules_btn = Rect::new(
            left_panel.x + left_panel.w - lang_w - 92.0,
            left_panel.y + 12.0,
            80.0,
            btn_h,
        );
        let new_game_btn = Rect::new(rules_btn.x - 114.0, left_panel.y + 12.0, 106.0, btn_h);
        let lang_switch = Rect::new(
            left_panel.x + left_panel.w - LANG_BTN_W - 12.0,
            left_panel.y + 12.0,
            LANG_BTN_W,
            LANG_BTN_H,
        );

        // Wooden framed felt dice table sits below the status/bonus header and above the roll button
        let felt_top = left_panel.y + 148.0;
        let felt_bottom = left_panel.y + left_panel.h - 104.0;
        let felt_rect = Rect::new(
            left_panel.x + 10.0,
            felt_top,
            left_panel.w - 20.0,
            (felt_bottom - felt_top).max(260.0),
        );

        let hold_h = (felt_rect.h * 0.30).clamp(108.0, 146.0);
        let hold_rail = Rect::new(
            felt_rect.x + 22.0,
            felt_rect.y + felt_rect.h - hold_h - 18.0,
            felt_rect.w - 44.0,
            hold_h,
        );

        let roll_w = (left_panel.w * 0.56).clamp(240.0, 360.0);
        let roll_button = Rect::new(
            left_panel.x + (left_panel.w - roll_w) * 0.5,
            left_panel.y + left_panel.h - 86.0,
            roll_w,
            52.0,
        );

        let dice_size = ((felt_rect.w - 70.0) / 11.4).clamp(26.0, 40.0);

        Self {
            screen_w: sw,
            screen_h: sh,
            left_panel,
            felt_rect,
            hold_rail,
            roll_button,
            new_game_btn,
            highscores_btn: new_game_btn,
            rules_btn,
            lang_switch,
            scorecard_rect,
            dice_size,
        }
    }

    pub fn die_arena_center(&self, index: usize) -> Vec2 {
        let usable_w = self.felt_rect.w - 72.0;
        let step = usable_w / 5.0;
        let x = self.felt_rect.x + 36.0 + step * (index as f32 + 0.5);
        let arena_top = self.felt_rect.y + 28.0;
        let arena_bottom = self.hold_rail.y - 16.0;
        let stagger = if index % 2 == 0 { -10.0 } else { 10.0 };
        let y = (arena_top + arena_bottom) * 0.5 + stagger;
        vec2(x, y)
    }

    pub fn die_hold_center(&self, index: usize) -> Vec2 {
        let usable_w = self.hold_rail.w - 24.0;
        let step = usable_w / 5.0;
        let x = self.hold_rail.x + 12.0 + step * (index as f32 + 0.5);
        let y = self.hold_rail.y + self.hold_rail.h * 0.55;
        vec2(x, y)
    }
}

/// Draw the outer warm tabletop background and left-side felt dice table + player/Bonusstatus HUD.
pub fn draw_table_and_hud(
    fonts: &Fonts,
    layout: &Layout,
    active_player: &Player,
    round: usize,
    rolls_used: u8,
    status_message: &str,
    preview_bonus_status: Option<i32>,
    mouse: Vec2,
    is_playing: bool,
    lang: Lang,
) -> (bool, bool) {
    // Rich dark walnut table backdrop (smooth subtle vignette without hard horizontal seam)
    clear_background(Color::new(0.11, 0.14, 0.13, 1.0));
    draw_smooth_ellipse(
        layout.screen_w * 0.5,
        layout.screen_h * 0.35,
        layout.screen_w * 0.68,
        layout.screen_h * 0.55,
        Color::new(0.14, 0.19, 0.17, 0.48),
    );

    let lp = layout.left_panel;
    // Left panel card backdrop
    draw_rounded_rect(
        lp.x,
        lp.y,
        lp.w,
        lp.h,
        16.0,
        Color::new(0.14, 0.19, 0.17, 0.96),
    );
    draw_rounded_rect_lines(
        lp.x,
        lp.y,
        lp.w,
        lp.h,
        16.0,
        1.5,
        Color::new(0.32, 0.42, 0.36, 0.5),
    );

    // Title & top utility buttons
    fonts.draw(
        t(lang, "title"),
        lp.x + 18.0,
        lp.y + 34.0,
        26.0,
        Color::new(0.97, 0.89, 0.65, 1.0),
        true,
    );
    let hover_new = draw_button(
        fonts,
        layout.new_game_btn,
        t(lang, "new_game"),
        14.0,
        Color::new(0.24, 0.30, 0.28, 1.0),
        Color::new(0.32, 0.40, 0.37, 1.0),
        Color::new(0.94, 0.95, 0.92, 1.0),
        true,
        mouse,
    );
    let hover_rules = draw_button(
        fonts,
        layout.rules_btn,
        t(lang, "rules"),
        14.0,
        Color::new(0.24, 0.30, 0.28, 1.0),
        Color::new(0.32, 0.40, 0.37, 1.0),
        Color::new(0.94, 0.95, 0.92, 1.0),
        true,
        mouse,
    );

    // Active Player Banner & Bonusstatus Gauge Card
    let info_y = lp.y + 52.0;
    let info_h = 84.0;
    let left_info_w = (lp.w - 42.0) * 0.54;
    let right_info_w = (lp.w - 42.0) - left_info_w - 10.0;

    // Active player card
    let p_rect = Rect::new(lp.x + 16.0, info_y, left_info_w, info_h);
    let p_col = PLAYER_COLORS[active_player.color_index % PLAYER_COLORS.len()];
    draw_rounded_rect(
        p_rect.x,
        p_rect.y,
        p_rect.w,
        p_rect.h,
        12.0,
        Color::new(0.18, 0.24, 0.22, 1.0),
    );
    draw_rounded_rect(
        p_rect.x + 5.0,
        p_rect.y + 8.0,
        5.0,
        p_rect.h - 16.0,
        2.5,
        p_col,
    );
    draw_rounded_rect_lines(
        p_rect.x,
        p_rect.y,
        p_rect.w,
        p_rect.h,
        12.0,
        1.2,
        Color::new(1.0, 1.0, 1.0, 0.12),
    );

    let kind_tag = match active_player.kind {
        PlayerKind::Human => t(lang, "human"),
        PlayerKind::Computer => t(lang, "computer"),
    };
    fonts.draw(
        &active_player.name,
        p_rect.x + 18.0,
        p_rect.y + 30.0,
        21.0,
        WHITE,
        true,
    );

    // Kind badge
    let badge_w = if active_player.kind == PlayerKind::Computer {
        74.0
    } else {
        64.0
    };
    let badge_rect = Rect::new(
        p_rect.x + p_rect.w - badge_w - 10.0,
        p_rect.y + 11.0,
        badge_w,
        22.0,
    );
    draw_rounded_rect(
        badge_rect.x,
        badge_rect.y,
        badge_rect.w,
        badge_rect.h,
        6.0,
        Color::new(p_col.r, p_col.g, p_col.b, 0.35),
    );
    fonts.draw_centered(
        kind_tag,
        badge_rect.x + badge_rect.w * 0.5,
        badge_rect.y + 11.0,
        12.0,
        Color::new(0.96, 0.97, 0.95, 1.0),
        true,
    );

    // Round & Roll indicator dots
    let round_str = fmt1(t(lang, "round"), round.min(13));
    fonts.draw(
        &round_str,
        p_rect.x + 18.0,
        p_rect.y + 56.0,
        14.0,
        Color::new(0.76, 0.84, 0.79, 1.0),
        false,
    );

    let roll_label = if is_playing {
        fmt1(t(lang, "roll"), rolls_used)
    } else {
        t(lang, "ready").to_string()
    };
    fonts.draw(
        &roll_label,
        p_rect.x + 18.0,
        p_rect.y + 74.0,
        13.0,
        Color::new(0.95, 0.84, 0.48, 1.0),
        true,
    );

    // 3 roll pips
    for i in 0..3 {
        let cx = p_rect.x + p_rect.w - 58.0 + (i as f32) * 18.0;
        let cy = p_rect.y + 66.0;
        let used = (i as u8) < rolls_used;
        let dot_col = if used {
            Color::new(0.95, 0.78, 0.28, 1.0)
        } else {
            Color::new(0.32, 0.40, 0.36, 1.0)
        };
        draw_circle(cx, cy, 5.5, dot_col);
        draw_circle_lines(cx, cy, 5.5, 1.2, Color::new(1.0, 1.0, 1.0, 0.22));
    }

    // Bonusstatus card
    let b_rect = Rect::new(p_rect.x + p_rect.w + 10.0, info_y, right_info_w, info_h);
    let raw_status = active_player.card.bonus_status();
    let shown_status = preview_bonus_status.unwrap_or(raw_status);
    let upper_sum = active_player.card.upper_sum();
    let bonus_earned = upper_sum >= UPPER_BONUS_THRESHOLD;
    let bonus_impossible = !active_player.card.bonus_reachable();

    let (b_tint, b_accent) = if bonus_earned {
        (
            Color::new(0.11, 0.34, 0.22, 1.0),
            Color::new(0.36, 0.90, 0.56, 1.0),
        )
    } else if bonus_impossible {
        (
            Color::new(0.30, 0.16, 0.16, 1.0),
            Color::new(0.92, 0.48, 0.44, 1.0),
        )
    } else if shown_status >= 0 {
        (
            Color::new(0.14, 0.28, 0.22, 1.0),
            Color::new(0.42, 0.88, 0.58, 1.0),
        )
    } else {
        (
            Color::new(0.30, 0.20, 0.16, 1.0),
            Color::new(0.97, 0.55, 0.42, 1.0),
        )
    };

    draw_rounded_rect(b_rect.x, b_rect.y, b_rect.w, b_rect.h, 12.0, b_tint);
    draw_rounded_rect_lines(
        b_rect.x,
        b_rect.y,
        b_rect.w,
        b_rect.h,
        12.0,
        1.4,
        Color::new(b_accent.r, b_accent.g, b_accent.b, 0.55),
    );

    fonts.draw(
        t(lang, "bonus_status_caps"),
        b_rect.x + 12.0,
        b_rect.y + 21.0,
        11.5,
        Color::new(0.86, 0.92, 0.88, 0.88),
        true,
    );

    let status_text = format_par_delta(shown_status);
    let preview_suffix =
        if preview_bonus_status.is_some() && preview_bonus_status != Some(raw_status) {
            format!(" {}", t(lang, "preview"))
        } else {
            String::new()
        };
    fonts.draw(
        &format!("{}{}", status_text, preview_suffix),
        b_rect.x + 12.0,
        b_rect.y + 51.0,
        26.0,
        b_accent,
        true,
    );

    let sub_text = if bonus_earned {
        fmt1(t(lang, "bonus_earned"), upper_sum)
    } else if bonus_impossible {
        fmt1(t(lang, "bonus_missed"), upper_sum)
    } else {
        fmt1(t(lang, "bonus_progress"), upper_sum)
    };
    fonts.draw(
        &sub_text,
        b_rect.x + 12.0,
        b_rect.y + 72.0,
        12.0,
        Color::new(0.86, 0.91, 0.87, 0.9),
        false,
    );

    // Mini progress bar toward 63
    let bar_w = (b_rect.w - 24.0).max(40.0);
    let bar_x = b_rect.x + 12.0;
    let bar_y = b_rect.y + 77.0;
    draw_rounded_rect(
        bar_x,
        bar_y,
        bar_w,
        4.0,
        2.0,
        Color::new(0.0, 0.0, 0.0, 0.35),
    );
    let frac = (upper_sum as f32 / UPPER_BONUS_THRESHOLD as f32).clamp(0.0, 1.0);
    if frac > 0.0 {
        draw_rounded_rect(bar_x, bar_y, bar_w * frac, 4.0, 2.0, b_accent);
    }

    // Wooden-framed green felt dice tray
    let fr = layout.felt_rect;
    // Outer mahogany frame
    draw_rounded_rect(
        fr.x - 2.0,
        fr.y + 3.0,
        fr.w + 4.0,
        fr.h + 4.0,
        20.0,
        Color::new(0.03, 0.05, 0.04, 0.55),
    );
    draw_rounded_rect(
        fr.x,
        fr.y,
        fr.w,
        fr.h,
        18.0,
        Color::new(0.39, 0.22, 0.12, 1.0),
    );
    draw_rounded_rect_lines(
        fr.x + 1.0,
        fr.y + 1.0,
        fr.w - 2.0,
        fr.h - 2.0,
        18.0,
        2.0,
        Color::new(0.58, 0.36, 0.21, 0.85),
    );

    // Inner felt surface
    let inset = 10.0;
    let inner = Rect::new(
        fr.x + inset,
        fr.y + inset,
        fr.w - inset * 2.0,
        fr.h - inset * 2.0,
    );
    draw_rounded_rect(
        inner.x,
        inner.y,
        inner.w,
        inner.h,
        12.0,
        Color::new(0.08, 0.34, 0.22, 1.0),
    );
    // Soft smooth radial felt highlight (48-segment concentric ellipses, no polygon edges)
    draw_smooth_ellipse(
        inner.x + inner.w * 0.5,
        inner.y + inner.h * 0.38,
        inner.w * 0.44,
        inner.h * 0.35,
        Color::new(0.12, 0.43, 0.28, 0.34),
    );
    draw_smooth_ellipse(
        inner.x + inner.w * 0.5,
        inner.y + inner.h * 0.36,
        inner.w * 0.30,
        inner.h * 0.23,
        Color::new(0.14, 0.48, 0.32, 0.28),
    );
    // Decorative stitched gold felt border
    draw_rounded_rect_lines(
        inner.x + 8.0,
        inner.y + 8.0,
        inner.w - 16.0,
        inner.h - 16.0,
        10.0,
        1.2,
        Color::new(0.86, 0.72, 0.34, 0.30),
    );

    // Arena top label
    fonts.draw_centered(
        t(lang, "dice_cup"),
        inner.x + inner.w * 0.5,
        inner.y + 22.0,
        12.0,
        Color::new(0.78, 0.90, 0.82, 0.55),
        true,
    );

    // Dedicated "Behalten" (Held) rail at bottom of felt tray
    let hr = layout.hold_rail;
    draw_rounded_rect(
        hr.x,
        hr.y,
        hr.w,
        hr.h,
        12.0,
        Color::new(0.05, 0.22, 0.15, 0.82),
    );
    draw_rounded_rect_lines(
        hr.x,
        hr.y,
        hr.w,
        hr.h,
        12.0,
        1.6,
        Color::new(0.88, 0.73, 0.30, 0.48),
    );
    fonts.draw_fitted(
        t(lang, "hold_rail"),
        hr.x + 14.0,
        hr.y + 19.0,
        hr.w - 28.0,
        12.0,
        8.5,
        Color::new(0.94, 0.84, 0.48, 0.85),
        true,
    );

    // 5 subtle slot outlines inside the hold rail
    for i in 0..5 {
        let c = layout.die_hold_center(i);
        let s = layout.dice_size * 1.18;
        draw_rounded_rect_lines(
            c.x - s,
            c.y - s * 0.84,
            s * 2.0,
            s * 1.68,
            8.0,
            1.2,
            Color::new(0.88, 0.74, 0.35, 0.22),
        );
        fonts.draw_centered(
            &format!("{}", i + 1),
            c.x,
            c.y,
            13.0,
            Color::new(0.85, 0.92, 0.86, 0.18),
            true,
        );
    }

    // Helpful status bar below roll button
    fonts.draw_centered_fitted(
        status_message,
        lp.x + lp.w * 0.5,
        lp.y + lp.h - 15.0,
        lp.w - 24.0,
        13.5,
        9.0,
        Color::new(0.83, 0.89, 0.85, 0.92),
        false,
    );

    (hover_new, hover_rules)
}

#[derive(Debug, Clone, Copy)]
pub struct ScorecardRenderOutput {
    pub hovered_category: Option<Category>,
    pub clicked_category: Option<Category>,
    pub clicked_player_header: Option<usize>,
    pub hud_bounds_valid: bool,
}

/// Draw the classic paper Kniffel Scorecard on the right panel for 1–4 players,
/// including the Bonusstatus row, live hover previews, and active flash highlights.
#[allow(clippy::too_many_arguments)]
pub fn draw_scorecard(
    fonts: &Fonts,
    layout: &Layout,
    players: &[Player],
    active_player_idx: usize,
    dice: [u8; 5],
    can_score_now: bool,
    keyboard_selected: Option<Category>,
    ai_preview_cat: Option<Category>,
    last_scored: Option<(usize, Category, f32)>,
    allow_header_rename: bool,
    header_editor: Option<&NameEditor>,
    mouse: Vec2,
    mouse_clicked: bool,
    lang: Lang,
) -> ScorecardRenderOutput {
    let sc = layout.scorecard_rect;
    // Paper shadow + warm cream card
    draw_rounded_rect(
        sc.x + 2.0,
        sc.y + 4.0,
        sc.w,
        sc.h,
        14.0,
        Color::new(0.0, 0.0, 0.0, 0.35),
    );
    draw_rounded_rect(
        sc.x,
        sc.y,
        sc.w,
        sc.h,
        14.0,
        Color::new(0.97, 0.95, 0.90, 1.0),
    );
    draw_rounded_rect_lines(
        sc.x,
        sc.y,
        sc.w,
        sc.h,
        14.0,
        1.5,
        Color::new(0.75, 0.70, 0.60, 0.9),
    );

    let num_players = players.len().max(1);
    let pad_x = 12.0;
    let pad_top = 10.0;
    let header_h = 46.0;
    let inner_x = sc.x + pad_x;
    let inner_w = sc.w - pad_x * 2.0;

    let label_col_w = if num_players <= 2 {
        (inner_w * 0.44).clamp(170.0, 240.0)
    } else if num_players == 3 {
        (inner_w * 0.37).clamp(155.0, 210.0)
    } else {
        (inner_w * 0.32).clamp(142.0, 185.0)
    };
    let player_col_w = (inner_w - label_col_w) / (num_players as f32);

    // 19 rows total:
    // 0..6: 1er..6er
    // 6: Gesamt oben
    // 7: Bonusstatus (Abweichung)
    // 8: Bonus (ab 63: +35)
    // 9: Oben mit Bonus
    // 10..16: Dreierpasch..Chance
    // 17: Unten gesamt
    // 18: Endsumme
    const TOTAL_ROWS: usize = 19;
    let table_top = sc.y + pad_top + header_h;
    let table_h = sc.h - pad_top * 2.0 - header_h - 4.0;
    let row_h = (table_h / (TOTAL_ROWS as f32)).max(24.0);

    // Header bar
    let header_y = sc.y + pad_top;
    fonts.draw(
        t(lang, "scorecard"),
        inner_x + 6.0,
        header_y + 24.0,
        16.0,
        Color::new(0.22, 0.25, 0.28, 1.0),
        true,
    );
    fonts.draw(
        t(lang, "deviation_points"),
        inner_x + 6.0,
        header_y + 39.0,
        11.0,
        Color::new(0.46, 0.45, 0.42, 1.0),
        false,
    );

    // Determine current leader(s) for subtle crown indicator
    let best_score = players
        .iter()
        .map(|p| p.card.grand_total())
        .max()
        .unwrap_or(0);
    let mut clicked_player_header: Option<usize> = None;

    for (pi, p) in players.iter().enumerate() {
        let col_x = inner_x + label_col_w + (pi as f32) * player_col_w;
        let is_active = pi == active_player_idx;
        let p_col = PLAYER_COLORS[p.color_index % PLAYER_COLORS.len()];

        // Active column vertical highlight (stops cleanly above the rounded ENDSUMME bar)
        if is_active {
            draw_rectangle(
                col_x,
                header_y,
                player_col_w,
                header_h + row_h * 18.0,
                Color::new(1.0, 0.95, 0.78, 0.55),
            );
        }

        // Top color bar on column header
        draw_rounded_rect(
            col_x + 4.0,
            header_y,
            player_col_w - 8.0,
            if is_active { 6.0 } else { 4.0 },
            2.0,
            p_col,
        );

        let name_hit = Rect::new(col_x + 4.0, header_y + 7.0, player_col_w - 8.0, 24.0);
        let is_editing_this = header_editor.and_then(|e| e.active_slot) == Some(pi);
        let is_hov_name = allow_header_rename && rect_contains(name_hit, mouse);

        if is_hov_name && mouse_clicked {
            clicked_player_header = Some(pi);
        }

        if is_editing_this {
            draw_rounded_rect(name_hit.x, name_hit.y, name_hit.w, name_hit.h, 5.0, WHITE);
            draw_rounded_rect_lines(
                name_hit.x, name_hit.y, name_hit.w, name_hit.h, 5.0, 1.6, p_col,
            );
            let font_sz = if num_players >= 4 { 12.0 } else { 13.5 };
            let shown = truncate_name(&p.name, 16);
            let m = fonts.measure(&shown, font_sz, true);
            let tx = (name_hit.x + (name_hit.w - m.width) * 0.5).max(name_hit.x + 5.0);
            if header_editor.map(|e| e.select_all).unwrap_or(false) && !shown.is_empty() {
                draw_rounded_rect(
                    tx - 2.0,
                    name_hit.y + 3.0,
                    (m.width + 4.0).min(name_hit.w - 8.0),
                    name_hit.h - 6.0,
                    3.0,
                    Color::new(0.20, 0.52, 0.88, 0.28),
                );
            }
            fonts.draw(
                &shown,
                tx,
                name_hit.y + 17.0,
                font_sz,
                Color::new(0.10, 0.12, 0.14, 1.0),
                true,
            );
            if let Some(ed) = header_editor {
                if !ed.select_all && ed.caret_visible() {
                    let cx = (tx + m.width + 1.5).min(name_hit.x + name_hit.w - 4.0);
                    draw_line(
                        cx,
                        name_hit.y + 4.0,
                        cx,
                        name_hit.y + name_hit.h - 4.0,
                        1.5,
                        p_col,
                    );
                }
            }
        } else {
            if is_hov_name {
                draw_rounded_rect(
                    name_hit.x,
                    name_hit.y,
                    name_hit.w,
                    name_hit.h,
                    5.0,
                    Color::new(p_col.r, p_col.g, p_col.b, 0.12),
                );
                draw_rounded_rect_lines(
                    name_hit.x,
                    name_hit.y,
                    name_hit.w,
                    name_hit.h,
                    5.0,
                    1.0,
                    Color::new(p_col.r, p_col.g, p_col.b, 0.45),
                );
            }
            let short_name = truncate_name(&p.name, if num_players >= 4 { 9 } else { 13 });
            fonts.draw_centered(
                &short_name,
                col_x + player_col_w * 0.5,
                header_y + 21.0,
                if num_players >= 4 { 13.0 } else { 14.5 },
                if is_active {
                    Color::new(0.10, 0.12, 0.14, 1.0)
                } else {
                    Color::new(0.32, 0.34, 0.36, 1.0)
                },
                is_active,
            );
        }
        let sub = if is_editing_this {
            t(lang, "enter_to_save")
        } else if is_hov_name {
            t(lang, "click_to_rename")
        } else {
            match p.kind {
                PlayerKind::Human => {
                    if is_active {
                        t(lang, "active")
                    } else {
                        t(lang, "human")
                    }
                }
                PlayerKind::Computer => {
                    if is_active {
                        t(lang, "ai_thinking")
                    } else {
                        t(lang, "computer")
                    }
                }
            }
        };
        fonts.draw_centered(
            sub,
            col_x + player_col_w * 0.5,
            header_y + 37.0,
            10.5,
            if is_active || is_editing_this || is_hov_name {
                p_col
            } else {
                Color::new(0.50, 0.50, 0.48, 1.0)
            },
            is_active || is_editing_this,
        );
    }

    // Horizontal divider under header
    draw_line(
        inner_x,
        table_top,
        inner_x + inner_w,
        table_top,
        1.8,
        Color::new(0.32, 0.30, 0.26, 0.8),
    );

    // Determine hovered category first so we can preview Bonusstatus cleanly
    let mut hovered_category: Option<Category> = None;
    let mut clicked_category: Option<Category> = None;

    if can_score_now {
        let active_col_x = inner_x + label_col_w + (active_player_idx as f32) * player_col_w;
        for &cat in &Category::ALL {
            if players[active_player_idx].card.is_filled(cat) {
                continue;
            }
            let r_idx = category_to_row(cat);
            let ry = table_top + (r_idx as f32) * row_h;
            let hit_row = Rect::new(inner_x, ry, inner_w, row_h);
            let hit_cell = Rect::new(active_col_x, ry, player_col_w, row_h);
            if rect_contains(hit_cell, mouse) || rect_contains(hit_row, mouse) {
                hovered_category = Some(cat);
                if mouse_clicked {
                    clicked_category = Some(cat);
                }
                break;
            }
        }
    }

    let highlighted_cat = hovered_category.or(keyboard_selected).or(ai_preview_cat);

    // Enterable-scoring highlight (user requirement):
    // after each roll, every still-free row for the active player where a value != 0 can be
    // entered gets a greenish underlay; the row with the highest enterable value additionally
    // gets a more intense tone and bold font. Filled rows are never highlighted.
    let active_card = &players[active_player_idx].card;
    let enterable: Vec<(Category, u32)> = if can_score_now {
        crate::rules::enterable_values(active_card, dice)
    } else {
        Vec::new()
    };
    let enterable_value = |cat: Category| -> Option<u32> {
        enterable.iter().find(|&&(c, _)| c == cat).map(|&(_, v)| v)
    };
    // Best-marking (green, bold): highest enterable value, with user rules applied
    // (`Auswahl.md`, see rules::best_categories):
    //  - With 3 or 4 identical dice the matching open upper section is preferred
    //    (exceptions: Full House, Kniffel, matching upper already filled).
    //  - Chance is only marked best when nothing else in the lower section scores
    //    and no open upper can reach par (fewer than three identicals possible).
    //  - With 4 identical dice, Viererpasch beats Dreierpasch on a tie.
    let best: Vec<Category> = if can_score_now {
        crate::rules::best_categories(active_card, dice)
    } else {
        Vec::new()
    };
    let is_best = |cat: Category| best.contains(&cat);

    let preview_bonus_status = if let Some(cat) = highlighted_cat {
        if can_score_now && cat.is_upper() && !players[active_player_idx].card.is_filled(cat) {
            let pts = crate::rules::score_category(
                dice,
                cat,
                players[active_player_idx].card.kniffel_scored_50(),
            );
            let delta = crate::rules::Scorecard::preview_par_delta(cat, pts).unwrap_or(0);
            Some(players[active_player_idx].card.bonus_status() + delta)
        } else {
            None
        }
    } else {
        None
    };

    // Draw all 19 rows
    for row_idx in 0..TOTAL_ROWS {
        let ry = table_top + (row_idx as f32) * row_h;
        let cy = ry + row_h * 0.5;

        // Row background styling
        let row_bg = match row_idx {
            7 => Color::new(0.90, 0.96, 0.91, 1.0), // Bonusstatus highlighted row!
            6 | 8 | 9 | 17 => Color::new(0.92, 0.90, 0.84, 0.85),
            18 => Color::new(0.16, 0.24, 0.20, 1.0), // Endsumme bold dark row
            _ if row_idx % 2 == 1 => Color::new(0.94, 0.92, 0.86, 0.45),
            _ => Color::new(0.0, 0.0, 0.0, 0.0),
        };
        if row_bg.a > 0.0 {
            if row_idx == 18 {
                draw_rounded_rect(inner_x, ry + 1.0, inner_w, row_h - 1.0, 6.0, row_bg);
            } else {
                draw_rectangle(inner_x, ry, inner_w, row_h, row_bg);
            }
        }

        // Greenish underlay for rows where the active player can enter a value != 0;
        // highest-value row additionally in a more intense tone (bold font applied to its text).
        if let Some(cat) = row_to_category(row_idx) {
            if can_score_now && !players[active_player_idx].card.is_filled(cat) {
                if enterable_value(cat).map(|v| v != 0).unwrap_or(false) {
                    draw_rectangle(
                        inner_x,
                        ry,
                        inner_w,
                        row_h,
                        Color::new(0.30, 0.78, 0.48, 0.24),
                    );
                }
                if is_best(cat) {
                    draw_rectangle(
                        inner_x,
                        ry,
                        inner_w,
                        row_h,
                        Color::new(0.14, 0.72, 0.38, 0.52),
                    );
                }
            }
        }

        // Highlight interactive category row on hover/select with a DARK underlay
        // ("dunkel unterlegtes Feld") — this is the field [Enter] auto-fills.
        if let Some(cat) = row_to_category(row_idx) {
            if highlighted_cat == Some(cat)
                && (can_score_now || ai_preview_cat == Some(cat))
                && !players[active_player_idx].card.is_filled(cat)
            {
                draw_rectangle(
                    inner_x,
                    ry,
                    inner_w,
                    row_h,
                    Color::new(0.10, 0.20, 0.14, 0.55),
                );
            }
        }

        // Left column label
        match row_to_category(row_idx) {
            Some(cat) => {
                let row_bold = can_score_now
                    && !players[active_player_idx].card.is_filled(cat)
                    && is_best(cat);
                fonts.draw(
                    cat.label(lang),
                    inner_x + 8.0,
                    cy + 5.0,
                    14.0,
                    Color::new(0.16, 0.18, 0.22, 1.0),
                    row_bold,
                );
                fonts.draw_right(
                    cat.short_hint(lang),
                    inner_x + label_col_w - 8.0,
                    cy,
                    11.0,
                    Color::new(0.50, 0.48, 0.44, 1.0),
                    false,
                );
            }
            None => {
                let (title, hint, col, bold) = match row_idx {
                    6 => (
                        t(lang, "upper_total"),
                        t(lang, "target_63"),
                        Color::new(0.20, 0.22, 0.25, 1.0),
                        true,
                    ),
                    7 => (
                        t(lang, "bonus_status"),
                        t(lang, "deviation"),
                        Color::new(0.08, 0.36, 0.20, 1.0),
                        true,
                    ),
                    8 => (
                        t(lang, "bonus"),
                        t(lang, "at_63_35"),
                        Color::new(0.20, 0.22, 0.25, 1.0),
                        true,
                    ),
                    9 => (
                        t(lang, "upper_bonus"),
                        "",
                        Color::new(0.14, 0.16, 0.20, 1.0),
                        true,
                    ),
                    17 => (
                        t(lang, "lower_total"),
                        "",
                        Color::new(0.20, 0.22, 0.25, 1.0),
                        true,
                    ),
                    18 => (
                        t(lang, "total"),
                        t(lang, "total_hint"),
                        Color::new(0.97, 0.90, 0.65, 1.0),
                        true,
                    ),
                    _ => ("", "", BLACK, false),
                };
                fonts.draw(
                    title,
                    inner_x + 8.0,
                    cy + 5.0,
                    if row_idx == 18 { 15.0 } else { 13.5 },
                    col,
                    bold,
                );
                if !hint.is_empty() {
                    let hcol = if row_idx == 18 {
                        Color::new(0.76, 0.84, 0.78, 0.8)
                    } else if row_idx == 7 {
                        Color::new(0.14, 0.46, 0.28, 0.9)
                    } else {
                        Color::new(0.48, 0.46, 0.42, 1.0)
                    };
                    fonts.draw_right(
                        hint,
                        inner_x + label_col_w - 8.0,
                        cy,
                        11.0,
                        hcol,
                        row_idx == 7,
                    );
                }
            }
        }

        // Player columns
        for (pi, p) in players.iter().enumerate() {
            let col_x = inner_x + label_col_w + (pi as f32) * player_col_w;
            let cx = col_x + player_col_w * 0.5;

            if let Some(cat) = row_to_category(row_idx) {
                // Flash animation on recently committed cell
                if let Some((l_pi, l_cat, timer)) = last_scored {
                    if l_pi == pi && l_cat == cat && timer > 0.0 {
                        let a = (timer / 0.55).clamp(0.0, 1.0) * 0.55;
                        draw_rectangle(
                            col_x + 2.0,
                            ry + 1.0,
                            player_col_w - 4.0,
                            row_h - 2.0,
                            Color::new(0.24, 0.76, 0.42, a),
                        );
                    }
                }

                if let Some(val) = p.card.get(cat) {
                    if let Some(delta) = p.card.upper_category_par_delta(cat) {
                        let d_col = if delta > 0 {
                            Color::new(0.10, 0.52, 0.26, 1.0)
                        } else if delta < 0 {
                            Color::new(0.76, 0.22, 0.18, 1.0)
                        } else {
                            Color::new(0.44, 0.44, 0.42, 1.0)
                        };
                        let main_txt = format!("{}", val);
                        let delta_txt = format!("({})", format_par_delta(delta));
                        if player_col_w >= 88.0 {
                            let m1 = fonts.measure(&main_txt, 14.5, true);
                            let m2 = fonts.measure(&delta_txt, 11.0, false);
                            let total_w = m1.width + 4.0 + m2.width;
                            let sx = cx - total_w * 0.5;
                            fonts.draw(
                                &main_txt,
                                sx,
                                cy + 5.0,
                                14.5,
                                Color::new(0.14, 0.16, 0.20, 1.0),
                                true,
                            );
                            fonts.draw(
                                &delta_txt,
                                sx + m1.width + 4.0,
                                cy + 4.5,
                                11.0,
                                d_col,
                                false,
                            );
                        } else {
                            fonts.draw_centered(
                                &main_txt,
                                cx,
                                cy,
                                14.0,
                                Color::new(0.14, 0.16, 0.20, 1.0),
                                true,
                            );
                        }
                    } else {
                        let txt = if val == 0 {
                            "—".to_string()
                        } else {
                            format!("{}", val)
                        };
                        let col = lower_cell_text_color(cat, val);
                        fonts.draw_centered(&txt, cx, cy, 14.5, col, true);
                    }
                } else if pi == active_player_idx && (can_score_now || ai_preview_cat == Some(cat))
                {
                    // Ghost score preview for the active player
                    let pts = crate::rules::score_category(dice, cat, p.card.kniffel_scored_50());
                    let is_hi = highlighted_cat == Some(cat);
                    if is_hi {
                        draw_rounded_rect(
                            col_x + 4.0,
                            ry + 2.0,
                            player_col_w - 8.0,
                            row_h - 4.0,
                            5.0,
                            if pts > 0 {
                                Color::new(0.14, 0.54, 0.34, 0.22)
                            } else {
                                Color::new(0.75, 0.25, 0.20, 0.16)
                            },
                        );
                    }
                    let txt = if let Some(d) = crate::rules::Scorecard::preview_par_delta(cat, pts)
                    {
                        if is_hi && player_col_w >= 88.0 {
                            format!("{} ({})", pts, format_par_delta(d))
                        } else {
                            format!("{}", pts)
                        }
                    } else {
                        format!("{}", pts)
                    };
                    let row_hi = pi == active_player_idx && is_best(cat);
                    let col = if is_hi || row_hi {
                        if pts > 0 {
                            Color::new(0.08, 0.46, 0.25, 1.0)
                        } else {
                            Color::new(0.76, 0.22, 0.18, 1.0)
                        }
                    } else if pts > 0 {
                        Color::new(0.16, 0.48, 0.62, 0.72)
                    } else {
                        Color::new(0.62, 0.60, 0.56, 0.55)
                    };
                    fonts.draw_centered(
                        &txt,
                        cx,
                        cy,
                        if is_hi || row_hi { 14.0 } else { 13.0 },
                        col,
                        is_hi || row_hi,
                    );
                }
            } else {
                // Summary rows
                match row_idx {
                    6 => {
                        let s = p.card.upper_sum();
                        fonts.draw_centered(
                            &format!("{}", s),
                            cx,
                            cy,
                            14.0,
                            Color::new(0.20, 0.22, 0.26, 1.0),
                            true,
                        );
                    }
                    7 => {
                        // BONUSSTATUS ROW (Golf-Abweichung)
                        let has_any_upper = p.card.upper_filled_count() > 0;
                        let st = if pi == active_player_idx {
                            preview_bonus_status.unwrap_or_else(|| p.card.bonus_status())
                        } else {
                            p.card.bonus_status()
                        };
                        let is_preview = pi == active_player_idx && preview_bonus_status.is_some();
                        let txt = if has_any_upper || is_preview {
                            format_par_delta(st)
                        } else {
                            "±0".to_string()
                        };
                        let (pill_bg, txt_col) = if !has_any_upper && !is_preview {
                            (
                                Color::new(0.84, 0.84, 0.80, 0.6),
                                Color::new(0.42, 0.42, 0.40, 1.0),
                            )
                        } else if st >= 0 {
                            (
                                Color::new(0.14, 0.62, 0.34, if is_preview { 0.30 } else { 0.20 }),
                                Color::new(0.07, 0.46, 0.22, 1.0),
                            )
                        } else {
                            (
                                Color::new(0.84, 0.26, 0.20, if is_preview { 0.28 } else { 0.18 }),
                                Color::new(0.74, 0.18, 0.14, 1.0),
                            )
                        };
                        draw_rounded_rect(
                            col_x + 8.0,
                            ry + 3.0,
                            player_col_w - 16.0,
                            row_h - 6.0,
                            6.0,
                            pill_bg,
                        );
                        fonts.draw_centered(&txt, cx, cy, 14.5, txt_col, true);
                    }
                    8 => {
                        let b = p.card.upper_bonus();
                        let (txt, col) = if b > 0 {
                            ("+35".to_string(), Color::new(0.08, 0.52, 0.24, 1.0))
                        } else if p.card.upper_filled_count() == 6 || !p.card.bonus_reachable() {
                            ("0".to_string(), Color::new(0.56, 0.52, 0.48, 1.0))
                        } else {
                            ("—".to_string(), Color::new(0.56, 0.54, 0.50, 1.0))
                        };
                        fonts.draw_centered(&txt, cx, cy, 14.0, col, b > 0);
                    }
                    9 => {
                        fonts.draw_centered(
                            &format!("{}", p.card.upper_total_with_bonus()),
                            cx,
                            cy,
                            14.5,
                            Color::new(0.14, 0.16, 0.20, 1.0),
                            true,
                        );
                    }
                    17 => {
                        fonts.draw_centered(
                            &format!("{}", p.card.lower_sum()),
                            cx,
                            cy,
                            14.0,
                            Color::new(0.18, 0.20, 0.24, 1.0),
                            true,
                        );
                    }
                    18 => {
                        let total = p.card.grand_total();
                        let is_leader = total > 0 && total == best_score;
                        let col = if is_leader {
                            Color::new(0.99, 0.86, 0.36, 1.0)
                        } else {
                            WHITE
                        };
                        let label = if is_leader && players.len() > 1 {
                            format!("#1 {}", total)
                        } else {
                            format!("{}", total)
                        };
                        fonts.draw_centered(&label, cx, cy, 16.0, col, true);
                    }
                    _ => {}
                }
            }
        }

        // Row grid line
        if row_idx < 18 {
            let line_w = if row_idx == 5 || row_idx == 9 || row_idx == 16 || row_idx == 17 {
                1.5
            } else {
                0.8
            };
            let line_col = if row_idx == 9 || row_idx == 17 {
                Color::new(0.32, 0.30, 0.26, 0.65)
            } else {
                Color::new(0.76, 0.72, 0.64, 0.75)
            };
            draw_line(
                inner_x,
                ry + row_h,
                inner_x + inner_w,
                ry + row_h,
                line_w,
                line_col,
            );
        }
    }

    // Vertical column dividers
    for pi in 0..num_players {
        let vx = inner_x + label_col_w + (pi as f32) * player_col_w;
        draw_line(
            vx,
            header_y + 4.0,
            vx,
            table_top + row_h * 18.0,
            1.0,
            Color::new(0.74, 0.70, 0.62, 0.7),
        );
    }

    ScorecardRenderOutput {
        hovered_category,
        clicked_category,
        clicked_player_header,
        hud_bounds_valid: sc.w > 200.0 && sc.h > 400.0 && row_h >= 24.0,
    }
}

fn category_to_row(cat: Category) -> usize {
    let idx = cat.index();
    if idx < 6 {
        idx
    } else {
        idx + 4 // skip rows 6, 7, 8, 9 (upper summaries + Bonusstatus)
    }
}

fn row_to_category(row: usize) -> Option<Category> {
    if row < 6 {
        Some(Category::ALL[row])
    } else if (10..=16).contains(&row) {
        Some(Category::ALL[row - 4])
    } else {
        None
    }
}

/// Text color for a committed lower-section cell value.
/// A Kniffel keeps its accent color for every stored value (50, 150, 250, ...).
fn lower_cell_text_color(cat: Category, val: u32) -> Color {
    if val == 0 {
        Color::new(0.56, 0.54, 0.50, 1.0)
    } else if cat == Category::Kniffel && val >= 50 {
        Color::new(0.76, 0.45, 0.04, 1.0)
    } else {
        Color::new(0.14, 0.16, 0.20, 1.0)
    }
}

fn truncate_name(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[derive(Debug, Clone, Default)]
pub struct NameEditor {
    pub active_slot: Option<usize>,
    pub select_all: bool,
    pub backspace_hold: f32,
    pub backspace_repeat: f32,
    pub caret_time: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameEditEvent {
    None,
    Editing,
    Confirmed,
}

impl NameEditor {
    pub fn is_editing(&self) -> bool {
        self.active_slot.is_some()
    }

    pub fn focus(&mut self, slot: usize) {
        if self.active_slot == Some(slot) {
            self.select_all = false;
        } else {
            self.active_slot = Some(slot);
            self.select_all = true;
        }
        self.caret_time = 0.0;
        self.backspace_hold = 0.0;
        self.backspace_repeat = 0.0;
        // Drain any stale queued characters from before clicking
        while get_char_pressed().is_some() {}
    }

    pub fn focus_and_clear(&mut self, slot: usize, target: &mut String) {
        target.clear();
        self.active_slot = Some(slot);
        self.select_all = false;
        self.caret_time = 0.0;
        self.backspace_hold = 0.0;
        self.backspace_repeat = 0.0;
        while get_char_pressed().is_some() {}
    }

    pub fn blur(&mut self) {
        self.active_slot = None;
        self.select_all = false;
        self.backspace_hold = 0.0;
        self.backspace_repeat = 0.0;
    }

    pub fn caret_visible(&self) -> bool {
        ((self.caret_time * 2.1) as u32) % 2 == 0
    }

    pub fn handle_input<FDefault>(
        &mut self,
        dt: f32,
        targets: &mut [&mut String],
        default_name: FDefault,
    ) -> NameEditEvent
    where
        FDefault: Fn(usize) -> String,
    {
        let slot_count = targets.len();
        let Some(slot_idx) = self.active_slot else {
            // Drain character queue whenever no text box is focused so old keypresses don't leak later
            while get_char_pressed().is_some() {}
            return NameEditEvent::None;
        };
        if slot_idx >= slot_count {
            self.blur();
            return NameEditEvent::None;
        }

        self.caret_time += dt;

        // Cmd+A / Ctrl+A selects all
        let mod_held = is_key_down(KeyCode::LeftSuper)
            || is_key_down(KeyCode::RightSuper)
            || is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl);
        if mod_held && is_key_pressed(KeyCode::A) {
            self.select_all = true;
            while get_char_pressed().is_some() {}
            return NameEditEvent::Editing;
        }

        // Handle typed printable characters (including German umlauts & spaces)
        while let Some(ch) = get_char_pressed() {
            if mod_held || ch.is_control() {
                continue;
            }
            let target = &mut *targets[slot_idx];
            if self.select_all {
                target.clear();
                self.select_all = false;
            }
            if target.chars().count() < 16 {
                target.push(ch);
                self.caret_time = 0.0;
            }
        }

        // Backspace / Delete with smooth key-repeat when held
        let bs_pressed = is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete);
        let bs_down = is_key_down(KeyCode::Backspace) || is_key_down(KeyCode::Delete);
        let mut do_backspace = false;
        if bs_pressed {
            do_backspace = true;
            self.backspace_hold = 0.0;
            self.backspace_repeat = 0.0;
        } else if bs_down {
            self.backspace_hold += dt;
            if self.backspace_hold >= 0.36 {
                self.backspace_repeat += dt;
                if self.backspace_repeat >= 0.05 {
                    self.backspace_repeat -= 0.05;
                    do_backspace = true;
                }
            }
        } else {
            self.backspace_hold = 0.0;
            self.backspace_repeat = 0.0;
        }

        if do_backspace {
            let target = &mut *targets[slot_idx];
            if self.select_all {
                target.clear();
                self.select_all = false;
            } else {
                target.pop();
            }
            self.caret_time = 0.0;
        }

        // Tab jumps to next (or Shift+Tab to previous) player name slot
        if is_key_pressed(KeyCode::Tab) && slot_count > 0 {
            let target = &mut *targets[slot_idx];
            if target.trim().is_empty() {
                *target = default_name(slot_idx);
            }
            let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            let next = if shift {
                (slot_idx + slot_count - 1) % slot_count
            } else {
                (slot_idx + 1) % slot_count
            };
            self.active_slot = Some(next);
            self.select_all = true;
            self.caret_time = 0.0;
            return NameEditEvent::Editing;
        }

        // Enter or Escape confirms and exits editing
        if is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::KpEnter)
            || is_key_pressed(KeyCode::Escape)
        {
            let target = &mut *targets[slot_idx];
            if target.trim().is_empty() {
                *target = default_name(slot_idx);
            } else {
                *target = target.trim().to_string();
            }
            self.blur();
            return NameEditEvent::Confirmed;
        }

        NameEditEvent::Editing
    }
}

#[derive(Debug, Clone)]
pub struct SetupSlot {
    pub name: String,
    pub kind: PlayerKind,
}

#[derive(Debug, Clone)]
pub struct SetupState {
    pub player_count: usize,
    pub slots: [SetupSlot; 4],
    pub editor: NameEditor,
}

impl Default for SetupState {
    fn default() -> Self {
        Self::for_lang(Lang::default())
    }
}

impl SetupState {
    /// Default slots with localized default player names.
    pub fn for_lang(lang: Lang) -> Self {
        let slot = |name: String, kind: PlayerKind| SetupSlot { name, kind };
        let mut st = Self {
            player_count: 2,
            slots: [
                slot(String::new(), PlayerKind::Human),
                slot(String::new(), PlayerKind::Computer),
                slot(String::new(), PlayerKind::Human),
                slot(String::new(), PlayerKind::Computer),
            ],
            editor: NameEditor::default(),
        };
        for i in 0..4 {
            st.slots[i].name = st.default_name_for(i, lang);
        }
        st
    }
}

impl SetupState {
    pub fn default_name_for(&self, idx: usize, lang: Lang) -> String {
        match self.slots[idx].kind {
            PlayerKind::Human => fmt1(t(lang, "player_default"), idx + 1),
            PlayerKind::Computer => fmt1(t(lang, "computer_default"), idx + 1),
        }
    }

    pub fn normalize_blank_slot(&mut self, idx: usize, lang: Lang) {
        if idx < 4 && self.slots[idx].name.trim().is_empty() {
            self.slots[idx].name = self.default_name_for(idx, lang);
        }
    }

    /// Overlay names saved in a previous session. Missing or blank entries keep
    /// the localized default names from `for_lang`.
    pub fn apply_saved_names(&mut self, names: &[String]) {
        for (slot, saved) in self.slots.iter_mut().zip(names.iter()) {
            let trimmed = saved.trim();
            if !trimmed.is_empty() {
                slot.name = trimmed.to_string();
            }
        }
    }

    /// Current names for all four setup slots.
    pub fn names(&self) -> [String; 4] {
        [
            self.slots[0].name.clone(),
            self.slots[1].name.clone(),
            self.slots[2].name.clone(),
            self.slots[3].name.clone(),
        ]
    }
}

/// Draw the Player Setup panel cleanly inside the left panel (with live 3D dice visible below it
/// and the live Kniffel Scorecard completely uncovered on the right!).
/// Returns `true` if the user clicked "Spiel starten".
pub fn draw_setup_panel(
    fonts: &Fonts,
    layout: &Layout,
    setup: &mut SetupState,
    mouse: Vec2,
    mouse_clicked: bool,
    lang: Lang,
) -> bool {
    let lp = layout.left_panel;
    let pad = 18.0;
    let card_x = lp.x + 12.0;
    let card_y = lp.y + 50.0;
    let card_w = lp.w - 24.0;
    // Leave generous room at the bottom of the left panel for the live 3D dice showcase on green felt!
    let card_h = (lp.h - 246.0).clamp(436.0, 496.0);

    // Warm cream setup card
    draw_rounded_rect(
        card_x + 3.0,
        card_y + 5.0,
        card_w,
        card_h,
        16.0,
        Color::new(0.0, 0.0, 0.0, 0.36),
    );
    draw_rounded_rect(
        card_x,
        card_y,
        card_w,
        card_h,
        16.0,
        Color::new(0.97, 0.95, 0.90, 1.0),
    );
    draw_rounded_rect_lines(
        card_x,
        card_y,
        card_w,
        card_h,
        16.0,
        1.8,
        Color::new(0.76, 0.63, 0.34, 0.85),
    );

    // Compact emerald top header (seamless top-rounded polygon)
    draw_top_rounded_rect(
        card_x,
        card_y,
        card_w,
        62.0,
        16.0,
        Color::new(0.10, 0.35, 0.23, 1.0),
    );
    fonts.draw_centered(
        t(lang, "setup_title"),
        card_x + card_w * 0.5,
        card_y + 24.0,
        21.0,
        Color::new(0.98, 0.88, 0.54, 1.0),
        true,
    );
    fonts.draw_centered(
        t(lang, "setup_sub"),
        card_x + card_w * 0.5,
        card_y + 47.0,
        12.5,
        Color::new(0.84, 0.94, 0.87, 0.95),
        false,
    );

    // Player count selector
    let mut y = card_y + 76.0;
    fonts.draw(
        t(lang, "how_many"),
        card_x + pad,
        y + 12.0,
        14.5,
        Color::new(0.16, 0.19, 0.22, 1.0),
        true,
    );
    y += 22.0;

    let count_gap = 10.0;
    let count_w = (card_w - pad * 2.0 - count_gap * 3.0) / 4.0;
    for n in 1..=4 {
        let r = Rect::new(
            card_x + pad + ((n - 1) as f32) * (count_w + count_gap),
            y,
            count_w,
            36.0,
        );
        let selected = setup.player_count == n;
        let bg = if selected {
            Color::new(0.12, 0.46, 0.28, 1.0)
        } else {
            Color::new(0.88, 0.85, 0.78, 1.0)
        };
        let hbg = if selected {
            Color::new(0.15, 0.54, 0.34, 1.0)
        } else {
            Color::new(0.82, 0.79, 0.71, 1.0)
        };
        let tc = if selected {
            WHITE
        } else {
            Color::new(0.22, 0.24, 0.26, 1.0)
        };
        let label = if n == 1 {
            t(lang, "one_player").to_string()
        } else {
            fmt1(t(lang, "n_players"), n)
        };
        let hovered = draw_button(fonts, r, &label, 14.0, bg, hbg, tc, true, mouse);
        if hovered && mouse_clicked {
            if let Some(prev) = setup.editor.active_slot {
                setup.normalize_blank_slot(prev, lang);
            }
            setup.player_count = n;
            setup.editor.blur();
        }
    }

    // Player rows (Mensch / Computer toggle + editable name)
    y += 50.0;
    fonts.draw(
        t(lang, "players_computer"),
        card_x + pad,
        y + 10.0,
        13.0,
        Color::new(0.32, 0.34, 0.36, 1.0),
        true,
    );
    y += 18.0;

    let row_step = 44.0;
    let mut clicked_inside_name = false;
    for i in 0..4 {
        let active_slot = i < setup.player_count;
        let row_r = Rect::new(
            card_x + pad,
            y + (i as f32) * row_step,
            card_w - pad * 2.0,
            38.0,
        );
        let p_col = PLAYER_COLORS[i];

        if !active_slot {
            draw_rounded_rect(
                row_r.x,
                row_r.y,
                row_r.w,
                row_r.h,
                8.0,
                Color::new(0.92, 0.90, 0.85, 0.55),
            );
            fonts.draw(
                &fmt1(t(lang, "slot_inactive"), i + 1),
                row_r.x + 14.0,
                row_r.y + 24.0,
                13.0,
                Color::new(0.58, 0.56, 0.52, 0.75),
                false,
            );
            continue;
        }

        draw_rounded_rect(
            row_r.x,
            row_r.y,
            row_r.w,
            row_r.h,
            8.0,
            Color::new(0.92, 0.90, 0.84, 1.0),
        );
        draw_rounded_rect(
            row_r.x + 4.0,
            row_r.y + 5.0,
            5.0,
            row_r.h - 10.0,
            2.5,
            p_col,
        );

        let name_box = Rect::new(row_r.x + 14.0, row_r.y + 4.0, row_r.w - 216.0, 30.0);
        let clear_btn = Rect::new(name_box.x + name_box.w - 24.0, name_box.y + 5.0, 20.0, 20.0);
        let is_editing = setup.editor.active_slot == Some(i);
        let is_hovered = rect_contains(name_box, mouse);
        let hov_clear = rect_contains(clear_btn, mouse);

        draw_rounded_rect(
            name_box.x,
            name_box.y,
            name_box.w,
            name_box.h,
            6.0,
            if is_editing {
                WHITE
            } else if is_hovered {
                Color::new(1.0, 0.99, 0.97, 1.0)
            } else {
                Color::new(0.98, 0.97, 0.94, 0.95)
            },
        );
        draw_rounded_rect_lines(
            name_box.x,
            name_box.y,
            name_box.w,
            name_box.h,
            6.0,
            if is_editing {
                2.0
            } else if is_hovered {
                1.4
            } else {
                1.0
            },
            if is_editing {
                p_col
            } else if is_hovered {
                Color::new(p_col.r, p_col.g, p_col.b, 0.65)
            } else {
                Color::new(0.76, 0.72, 0.65, 0.9)
            },
        );

        let text_x = name_box.x + 10.0;
        let name_str = &setup.slots[i].name;
        let text_m = fonts.measure(name_str, 14.0, is_editing);

        if is_editing && setup.editor.select_all && !name_str.is_empty() {
            draw_rounded_rect(
                text_x - 2.0,
                name_box.y + 4.0,
                (text_m.width + 4.0).min(name_box.w - 34.0),
                name_box.h - 8.0,
                3.0,
                Color::new(0.20, 0.52, 0.88, 0.26),
            );
        }

        if name_str.is_empty() && is_editing {
            fonts.draw(
                t(lang, "enter_name"),
                text_x,
                name_box.y + 20.0,
                13.0,
                Color::new(0.62, 0.60, 0.56, 0.9),
                false,
            );
        } else {
            fonts.draw(
                name_str,
                text_x,
                name_box.y + 20.0,
                14.0,
                Color::new(0.14, 0.16, 0.20, 1.0),
                is_editing,
            );
        }

        // Blinking caret when focused (and not select-all)
        if is_editing && !setup.editor.select_all && setup.editor.caret_visible() {
            let caret_x = (text_x + text_m.width + 1.5).min(name_box.x + name_box.w - 28.0);
            draw_line(
                caret_x,
                name_box.y + 6.0,
                caret_x,
                name_box.y + name_box.h - 6.0,
                1.6,
                p_col,
            );
        }

        // Clear ("×") button inside the box when editing or hovered with non-empty text
        if (is_editing || is_hovered) && !name_str.is_empty() {
            let c_bg = if hov_clear {
                Color::new(0.76, 0.28, 0.24, 0.22)
            } else {
                Color::new(0.55, 0.53, 0.48, 0.16)
            };
            draw_circle(
                clear_btn.x + clear_btn.w * 0.5,
                clear_btn.y + clear_btn.h * 0.5,
                8.5,
                c_bg,
            );
            fonts.draw_centered(
                "×",
                clear_btn.x + clear_btn.w * 0.5,
                clear_btn.y + clear_btn.h * 0.5 - 0.5,
                13.5,
                if hov_clear {
                    Color::new(0.74, 0.20, 0.18, 1.0)
                } else {
                    Color::new(0.42, 0.40, 0.36, 0.9)
                },
                true,
            );
        } else if !is_editing {
            // Subtle "Ändern" affordance hint on idle boxes so users immediately notice editability
            fonts.draw_right(
                t(lang, "rename"),
                name_box.x + name_box.w - 8.0,
                name_box.y + name_box.h * 0.5,
                10.5,
                Color::new(0.56, 0.54, 0.49, 0.65),
                false,
            );
        }

        if is_hovered && mouse_clicked {
            if let Some(prev) = setup.editor.active_slot {
                if prev != i {
                    setup.normalize_blank_slot(prev, lang);
                }
            }
            if hov_clear && !setup.slots[i].name.is_empty() {
                setup.editor.focus_and_clear(i, &mut setup.slots[i].name);
            } else {
                setup.editor.focus(i);
            }
            clicked_inside_name = true;
        }

        let human_btn = Rect::new(row_r.x + row_r.w - 194.0, row_r.y + 4.0, 90.0, 30.0);
        let cpu_btn = Rect::new(row_r.x + row_r.w - 98.0, row_r.y + 4.0, 92.0, 30.0);
        let is_human = setup.slots[i].kind == PlayerKind::Human;

        let h_hov = draw_button(
            fonts,
            human_btn,
            t(lang, "human"),
            12.5,
            if is_human {
                p_col
            } else {
                Color::new(0.84, 0.81, 0.75, 1.0)
            },
            if is_human {
                p_col
            } else {
                Color::new(0.78, 0.75, 0.69, 1.0)
            },
            if is_human {
                WHITE
            } else {
                Color::new(0.32, 0.34, 0.36, 1.0)
            },
            true,
            mouse,
        );
        if h_hov && mouse_clicked {
            setup.slots[i].kind = PlayerKind::Human;
            if setup.slots[i].name == fmt1(t(lang, "computer_default"), i + 1) {
                setup.slots[i].name = fmt1(t(lang, "player_default"), i + 1);
            }
        }

        let c_hov = draw_button(
            fonts,
            cpu_btn,
            t(lang, "computer"),
            12.5,
            if !is_human {
                Color::new(0.24, 0.34, 0.44, 1.0)
            } else {
                Color::new(0.84, 0.81, 0.75, 1.0)
            },
            if !is_human {
                Color::new(0.30, 0.42, 0.54, 1.0)
            } else {
                Color::new(0.78, 0.75, 0.69, 1.0)
            },
            if !is_human {
                WHITE
            } else {
                Color::new(0.32, 0.34, 0.36, 1.0)
            },
            true,
            mouse,
        );
        if c_hov && mouse_clicked {
            setup.slots[i].kind = PlayerKind::Computer;
            if setup.slots[i].name == fmt1(t(lang, "player_default"), i + 1) {
                setup.slots[i].name = fmt1(t(lang, "computer_default"), i + 1);
            }
        }
    }

    if mouse_clicked && !clicked_inside_name {
        if let Some(prev) = setup.editor.active_slot {
            setup.normalize_blank_slot(prev, lang);
        }
        setup.editor.blur();
    }

    // Bonusstatus explanation callout
    let tip_y = y + 4.0 * row_step + 8.0;
    let tip_r = Rect::new(card_x + pad, tip_y, card_w - pad * 2.0, 50.0);
    draw_rounded_rect(
        tip_r.x,
        tip_r.y,
        tip_r.w,
        tip_r.h,
        9.0,
        Color::new(0.88, 0.95, 0.90, 1.0),
    );
    draw_rounded_rect_lines(
        tip_r.x,
        tip_r.y,
        tip_r.w,
        tip_r.h,
        9.0,
        1.2,
        Color::new(0.18, 0.56, 0.34, 0.45),
    );
    fonts.draw_fitted(
        t(lang, "bonus_tip1"),
        tip_r.x + 11.0,
        tip_r.y + 19.0,
        tip_r.w - 22.0,
        12.5,
        9.5,
        Color::new(0.08, 0.40, 0.22, 1.0),
        true,
    );
    fonts.draw_fitted(
        t(lang, "bonus_tip2"),
        tip_r.x + 11.0,
        tip_r.y + 38.0,
        tip_r.w - 22.0,
        12.0,
        9.5,
        Color::new(0.18, 0.26, 0.22, 1.0),
        false,
    );

    // Start Game button (width grows for longer translations)
    let start_label = t(lang, "start_game");
    let start_w = (fonts.measure(start_label, 16.5, true).width + 48.0)
        .max(250.0)
        .min(card_w - 40.0);
    let start_btn = Rect::new(
        card_x + (card_w - start_w) * 0.5,
        tip_y + 64.0,
        start_w,
        46.0,
    );
    let hovered_start = draw_button(
        fonts,
        start_btn,
        start_label,
        16.5,
        Color::new(0.12, 0.50, 0.30, 1.0),
        Color::new(0.16, 0.60, 0.36, 1.0),
        WHITE,
        true,
        mouse,
    );

    // Live green-felt 3D dice showcase box beneath the setup card
    let tray_y = card_y + card_h + 14.0;
    let tray_h = (lp.y + lp.h - tray_y - 14.0).max(116.0);
    let tray_r = Rect::new(card_x, tray_y, card_w, tray_h);
    draw_rounded_rect(
        tray_r.x,
        tray_r.y,
        tray_r.w,
        tray_r.h,
        16.0,
        Color::new(0.39, 0.22, 0.12, 1.0),
    );
    draw_rounded_rect(
        tray_r.x + 8.0,
        tray_r.y + 8.0,
        tray_r.w - 16.0,
        tray_r.h - 16.0,
        11.0,
        Color::new(0.08, 0.34, 0.22, 1.0),
    );
    draw_rounded_rect_lines(
        tray_r.x + 14.0,
        tray_r.y + 14.0,
        tray_r.w - 28.0,
        tray_r.h - 28.0,
        8.0,
        1.0,
        Color::new(0.86, 0.72, 0.34, 0.28),
    );

    hovered_start && mouse_clicked
}

/// Compute the 5 showcase 3D dice centers for the setup screen tray.
pub fn setup_dice_center(layout: &Layout, index: usize) -> Vec2 {
    let lp = layout.left_panel;
    let card_y = lp.y + 50.0;
    let card_h = (lp.h - 246.0).clamp(436.0, 496.0);
    let tray_y = card_y + card_h + 14.0;
    let tray_h = (lp.y + lp.h - tray_y - 14.0).max(116.0);
    let usable_w = (lp.w - 24.0) - 64.0;
    let step = usable_w / 5.0;
    let x = lp.x + 12.0 + 32.0 + step * (index as f32 + 0.5);
    let y = tray_y + tray_h * 0.52;
    vec2(x, y)
}

/// Handle keyboard typing when a player name field is focused on the setup screen.
pub fn handle_setup_text_input(setup: &mut SetupState, dt: f32, lang: Lang) -> NameEditEvent {
    let count = setup.player_count.min(4);
    let kinds = [
        setup.slots[0].kind,
        setup.slots[1].kind,
        setup.slots[2].kind,
        setup.slots[3].kind,
    ];
    let [s0, s1, s2, s3] = &mut setup.slots;
    let mut refs = [&mut s0.name, &mut s1.name, &mut s2.name, &mut s3.name];
    setup
        .editor
        .handle_input(dt, &mut refs[..count], |idx| match kinds[idx] {
            PlayerKind::Human => fmt1(t(lang, "player_default"), idx + 1),
            PlayerKind::Computer => fmt1(t(lang, "computer_default"), idx + 1),
        })
}

/// Handle keyboard typing when editing a player's name inline in the Scorecard header during gameplay.
pub fn handle_in_game_name_input(
    editor: &mut NameEditor,
    players: &mut [Player],
    setup: &mut SetupState,
    dt: f32,
    lang: Lang,
) -> NameEditEvent {
    let kinds: Vec<PlayerKind> = players.iter().map(|p| p.kind).collect();
    let mut refs: Vec<&mut String> = players.iter_mut().map(|p| &mut p.name).collect();
    let ev = editor.handle_input(dt, &mut refs, |idx| match kinds[idx] {
        PlayerKind::Human => fmt1(t(lang, "player_default"), idx + 1),
        PlayerKind::Computer => fmt1(t(lang, "computer_default"), idx + 1),
    });
    // Keep SetupState in sync so "Nochmal spielen" / "Neue Auswahl" remember edited names
    for (i, p) in players.iter().enumerate() {
        if i < 4 {
            setup.slots[i].name = p.name.clone();
        }
    }
    ev
}

/// Draw the Rules & Bonusstatus Help Overlay. Returns `true` when closed.
pub fn draw_rules_overlay(
    fonts: &Fonts,
    sw: f32,
    sh: f32,
    mouse: Vec2,
    mouse_clicked: bool,
    lang: Lang,
) -> bool {
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.05, 0.04, 0.66));
    let w = 720.0f32.min(sw - 40.0);
    let h = 560.0f32.min(sh - 40.0);
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;

    draw_rounded_rect(
        x + 4.0,
        y + 6.0,
        w,
        h,
        18.0,
        Color::new(0.0, 0.0, 0.0, 0.45),
    );
    draw_rounded_rect(x, y, w, h, 18.0, Color::new(0.97, 0.95, 0.90, 1.0));
    draw_rounded_rect_lines(x, y, w, h, 18.0, 2.0, Color::new(0.76, 0.63, 0.34, 0.85));

    fonts.draw_fitted(
        t(lang, "rules_title"),
        x + 26.0,
        y + 40.0,
        w - 52.0,
        20.0,
        11.0,
        Color::new(0.10, 0.35, 0.23, 1.0),
        true,
    );

    let lines = [
        (t(lang, "rules_flow_h"), true),
        (t(lang, "rules_flow1"), false),
        (t(lang, "rules_flow2"), false),
        (t(lang, "rules_flow3"), false),
        (t(lang, "rules_flow4"), false),
        ("", false),
        (t(lang, "rules_upper_h"), true),
        (t(lang, "rules_upper1"), false),
        (t(lang, "rules_upper2"), false),
        (t(lang, "rules_upper3"), false),
        (t(lang, "rules_upper4"), false),
        (t(lang, "rules_upper5"), false),
        ("", false),
        (t(lang, "rules_lower_h"), true),
        (t(lang, "rules_lower1"), false),
        (t(lang, "rules_lower2"), false),
        (t(lang, "rules_lower3"), false),
        (t(lang, "rules_lower4"), false),
        (t(lang, "rules_lower5"), false),
        (t(lang, "rules_lower6"), false),
        (t(lang, "rules_lower7"), false),
        (t(lang, "rules_joker"), false),
    ];

    let mut ly = y + 72.0;
    for (line, bold) in lines {
        if line.is_empty() {
            ly += 8.0;
        } else {
            let col = if bold {
                Color::new(0.10, 0.38, 0.24, 1.0)
            } else {
                Color::new(0.20, 0.22, 0.25, 1.0)
            };
            fonts.draw_fitted(
                line,
                x + 26.0,
                ly,
                w - 52.0,
                if bold { 14.5 } else { 13.0 },
                9.5,
                col,
                bold,
            );
            ly += 19.0;
        }
    }

    let close_btn = Rect::new(x + (w - 170.0) * 0.5, y + h - 58.0, 170.0, 40.0);
    let hov = draw_button(
        fonts,
        close_btn,
        t(lang, "rules_close"),
        15.0,
        Color::new(0.12, 0.48, 0.29, 1.0),
        Color::new(0.16, 0.58, 0.35, 1.0),
        WHITE,
        true,
        mouse,
    );
    hov && mouse_clicked
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HighscoreTab {
    Humans,
    Computers,
    #[default]
    All,
}

pub enum HighscoreAction {
    None,
    Close,
    Tab(HighscoreTab),
}

/// Draw the tabbed highscore overlay. Returns what the user clicked.
pub fn draw_highscores_overlay(
    fonts: &Fonts,
    sw: f32,
    sh: f32,
    entries: &[HighscoreEntry],
    tab: HighscoreTab,
    mouse: Vec2,
    mouse_clicked: bool,
    lang: Lang,
) -> HighscoreAction {
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.05, 0.04, 0.66));
    let w = 620.0f32.min(sw - 40.0);
    let h = 600.0f32.min(sh - 40.0);
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;

    draw_rounded_rect(
        x + 4.0,
        y + 6.0,
        w,
        h,
        18.0,
        Color::new(0.0, 0.0, 0.0, 0.45),
    );
    draw_rounded_rect(x, y, w, h, 18.0, Color::new(0.97, 0.95, 0.90, 1.0));
    draw_rounded_rect_lines(x, y, w, h, 18.0, 2.0, Color::new(0.76, 0.63, 0.34, 0.85));

    fonts.draw_centered_fitted(
        t(lang, "highscores"),
        x + w * 0.5,
        y + 34.0,
        w - 60.0,
        24.0,
        14.0,
        Color::new(0.10, 0.35, 0.23, 1.0),
        true,
    );

    // Tabs
    let tab_y = y + 58.0;
    let tab_gap = 8.0;
    let tab_w = (w - 52.0 - tab_gap * 2.0) / 3.0;
    let tabs = [
        (HighscoreTab::Humans, "hs_tab_humans"),
        (HighscoreTab::Computers, "hs_tab_computers"),
        (HighscoreTab::All, "hs_tab_all"),
    ];
    for (i, (tab_id, key)) in tabs.iter().enumerate() {
        let r = Rect::new(x + 26.0 + i as f32 * (tab_w + tab_gap), tab_y, tab_w, 36.0);
        let active = *tab_id == tab;
        let (bg, hover_bg, text_col) = if active {
            (
                Color::new(0.12, 0.50, 0.30, 1.0),
                Color::new(0.16, 0.60, 0.36, 1.0),
                WHITE,
            )
        } else {
            (
                Color::new(0.86, 0.83, 0.76, 1.0),
                Color::new(0.80, 0.77, 0.70, 1.0),
                Color::new(0.24, 0.26, 0.28, 1.0),
            )
        };
        if draw_button(
            fonts,
            r,
            t(lang, key),
            14.0,
            bg,
            hover_bg,
            text_col,
            true,
            mouse,
        ) && mouse_clicked
            && !active
        {
            return HighscoreAction::Tab(*tab_id);
        }
    }

    let list_top = y + 110.0;
    let close_btn = Rect::new(x + (w - 170.0) * 0.5, y + h - 58.0, 170.0, 40.0);
    let rows_top = list_top + 26.0;
    let list_bottom = close_btn.y - 14.0;
    let row_h = ((list_bottom - rows_top) / TOP_N as f32).clamp(22.0, 34.0);

    // Column headers
    let name_x = x + 74.0;
    let score_x = x + w - 176.0;
    let date_x = x + w - 28.0;
    let header_col = Color::new(0.38, 0.40, 0.38, 1.0);
    fonts.draw(
        t(lang, "hs_name"),
        name_x,
        list_top + 16.0,
        12.0,
        header_col,
        true,
    );
    fonts.draw_right(
        t(lang, "hs_points"),
        score_x,
        list_top + 16.0,
        12.0,
        header_col,
        true,
    );
    fonts.draw_right(
        t(lang, "hs_date"),
        date_x,
        list_top + 16.0,
        12.0,
        header_col,
        true,
    );

    let rows = match tab {
        HighscoreTab::Humans => highscores::top(entries, Some(HighscoreKind::Human), TOP_N),
        HighscoreTab::Computers => highscores::top(entries, Some(HighscoreKind::Computer), TOP_N),
        HighscoreTab::All => highscores::top(entries, None, TOP_N),
    };

    if rows.is_empty() {
        fonts.draw_centered(
            t(lang, "hs_empty"),
            x + w * 0.5,
            rows_top + row_h * 2.0,
            15.0,
            Color::new(0.40, 0.42, 0.40, 1.0),
            false,
        );
    } else {
        for (i, entry) in rows.iter().enumerate() {
            let ry = rows_top + i as f32 * row_h;
            if i % 2 == 0 {
                draw_rectangle(
                    x + 22.0,
                    ry,
                    w - 44.0,
                    row_h - 2.0,
                    Color::new(0.93, 0.91, 0.85, 0.7),
                );
            }
            let bold = i == 0;
            fonts.draw_right(
                &format!("{}.", i + 1),
                x + 56.0,
                ry + row_h * 0.5,
                12.5,
                Color::new(0.40, 0.42, 0.40, 1.0),
                bold,
            );
            fonts.draw(
                &truncate_name(&entry.name, 22),
                name_x,
                ry + row_h * 0.5 + 4.0,
                14.0,
                Color::new(0.14, 0.16, 0.20, 1.0),
                bold,
            );
            fonts.draw_right(
                &format!("{}", entry.score),
                score_x,
                ry + row_h * 0.5,
                14.5,
                Color::new(0.10, 0.32, 0.20, 1.0),
                true,
            );
            fonts.draw_right(
                &entry.date,
                date_x,
                ry + row_h * 0.5,
                12.0,
                Color::new(0.40, 0.42, 0.40, 1.0),
                false,
            );
        }
    }

    let hov = draw_button(
        fonts,
        close_btn,
        t(lang, "hs_close"),
        15.0,
        Color::new(0.12, 0.48, 0.29, 1.0),
        Color::new(0.16, 0.58, 0.35, 1.0),
        WHITE,
        true,
        mouse,
    );
    if hov && mouse_clicked {
        return HighscoreAction::Close;
    }

    HighscoreAction::None
}

pub enum GameOverAction {
    None,
    PlayAgain,
    NewSetup,
    InspectBoard,
    Highscores,
}

/// Draw the dimmed backdrop behind the Game Over overlay (so confetti can layer in front of it).
pub fn draw_game_over_backdrop(sw: f32, sh: f32) {
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.05, 0.04, 0.64));
}

/// Draw the Game Over standings card with Bonusstatus breakdown.
pub fn draw_game_over_overlay(
    fonts: &Fonts,
    sw: f32,
    sh: f32,
    players: &[Player],
    mouse: Vec2,
    mouse_clicked: bool,
    lang: Lang,
) -> GameOverAction {
    let w = 540.0f32.min(sw - 40.0);
    let h = 420.0f32.min(sh - 40.0);
    let x = (sw - w) * 0.5;
    let y = (sh - h) * 0.5;

    draw_rounded_rect(
        x + 4.0,
        y + 8.0,
        w,
        h,
        20.0,
        Color::new(0.0, 0.0, 0.0, 0.48),
    );
    draw_rounded_rect(x, y, w, h, 20.0, Color::new(0.97, 0.95, 0.90, 1.0));
    draw_rounded_rect_lines(x, y, w, h, 20.0, 2.2, Color::new(0.86, 0.70, 0.28, 0.95));

    // Seamless top-rounded banner
    draw_top_rounded_rect(x, y, w, 80.0, 20.0, Color::new(0.10, 0.35, 0.23, 1.0));

    let mut ranked: Vec<&Player> = players.iter().collect();
    ranked.sort_by(|a, b| b.card.grand_total().cmp(&a.card.grand_total()));

    let headline = if ranked.len() == 1 {
        fmt1(t(lang, "game_over_solo"), ranked[0].card.grand_total())
    } else if ranked.len() >= 2 && ranked[0].card.grand_total() == ranked[1].card.grand_total() {
        fmt1(t(lang, "tie"), ranked[0].card.grand_total())
    } else {
        fmt1(t(lang, "winner"), &ranked[0].name)
    };
    fonts.draw_centered(
        &headline,
        x + w * 0.5,
        y + 40.0,
        24.0,
        Color::new(0.99, 0.88, 0.46, 1.0),
        true,
    );

    let pad = 26.0;
    let mut ry = y + 102.0;
    for (rank, p) in ranked.iter().enumerate() {
        let rr = Rect::new(x + pad, ry, w - pad * 2.0, 52.0);
        let p_col = PLAYER_COLORS[p.color_index % PLAYER_COLORS.len()];
        let row_bg = if rank == 0 {
            Color::new(0.99, 0.95, 0.80, 1.0)
        } else {
            Color::new(0.92, 0.90, 0.85, 1.0)
        };
        draw_rounded_rect(rr.x, rr.y, rr.w, rr.h, 10.0, row_bg);
        draw_rounded_rect(rr.x + 4.0, rr.y + 6.0, 5.0, rr.h - 12.0, 2.5, p_col);

        let place = format!("{}.", rank + 1);
        fonts.draw(&place, rr.x + 18.0, rr.y + 32.0, 18.0, p_col, true);
        fonts.draw(
            &p.name,
            rr.x + 48.0,
            rr.y + 24.0,
            16.0,
            Color::new(0.14, 0.16, 0.20, 1.0),
            true,
        );

        let bonus_txt = if p.card.upper_bonus() > 0 {
            fmt1(t(lang, "bonus_35"), format_par_delta(p.card.bonus_status()))
        } else {
            fmt1(t(lang, "no_bonus"), format_par_delta(p.card.bonus_status()))
        };
        fonts.draw(
            &bonus_txt,
            rr.x + 48.0,
            rr.y + 43.0,
            12.0,
            Color::new(0.36, 0.40, 0.38, 1.0),
            false,
        );

        fonts.draw_right(
            &fmt1(t(lang, "pts"), p.card.grand_total()),
            rr.x + rr.w - 16.0,
            rr.y + 26.0,
            19.0,
            Color::new(0.10, 0.32, 0.20, 1.0),
            true,
        );
        ry += 60.0;
    }

    let btn_y = y + h - 66.0;
    let gap = 8.0;
    let btn_w = (w - pad * 2.0 - gap * 3.0) / 4.0;
    let btn1 = Rect::new(x + pad, btn_y, btn_w, 44.0);
    let btn2 = Rect::new(btn1.x + btn_w + gap, btn_y, btn_w, 44.0);
    let btn3 = Rect::new(btn2.x + btn_w + gap, btn_y, btn_w, 44.0);
    let btn4 = Rect::new(btn3.x + btn_w + gap, btn_y, btn_w, 44.0);

    if draw_button(
        fonts,
        btn1,
        t(lang, "play_again"),
        12.5,
        Color::new(0.12, 0.50, 0.30, 1.0),
        Color::new(0.16, 0.60, 0.36, 1.0),
        WHITE,
        true,
        mouse,
    ) && mouse_clicked
    {
        return GameOverAction::PlayAgain;
    }
    if draw_button(
        fonts,
        btn2,
        t(lang, "new_setup"),
        12.5,
        Color::new(0.26, 0.34, 0.42, 1.0),
        Color::new(0.32, 0.42, 0.52, 1.0),
        WHITE,
        true,
        mouse,
    ) && mouse_clicked
    {
        return GameOverAction::NewSetup;
    }
    if draw_button(
        fonts,
        btn3,
        t(lang, "inspect_board"),
        12.0,
        Color::new(0.46, 0.44, 0.38, 1.0),
        Color::new(0.55, 0.52, 0.45, 1.0),
        WHITE,
        true,
        mouse,
    ) && mouse_clicked
    {
        return GameOverAction::InspectBoard;
    }
    if draw_button(
        fonts,
        btn4,
        t(lang, "highscores"),
        12.5,
        Color::new(0.24, 0.40, 0.56, 1.0),
        Color::new(0.30, 0.50, 0.68, 1.0),
        WHITE,
        true,
        mouse,
    ) && mouse_clicked
    {
        return GameOverAction::Highscores;
    }

    GameOverAction::None
}

#[cfg(test)]
mod tests {
    use super::{lower_cell_text_color, truncate_name};
    use crate::rules::Category;

    #[test]
    fn long_names_are_truncated_for_highscore_rows() {
        assert_eq!(truncate_name("Anna", 10), "Anna");
        let long = truncate_name("Ein sehr langer Spielername", 12);
        assert_eq!(long.chars().count(), 12);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn extra_kniffel_keeps_the_kniffel_accent_color() {
        let accent = (0.76, 0.45, 0.04, 1.0);
        for val in [50, 150, 250] {
            let c = lower_cell_text_color(Category::Kniffel, val);
            assert_eq!((c.r, c.g, c.b, c.a), accent, "value {val}");
        }
        let zero = lower_cell_text_color(Category::Kniffel, 0);
        assert_eq!((zero.r, zero.g, zero.b, zero.a), (0.56, 0.54, 0.50, 1.0));
        let chance = lower_cell_text_color(Category::Chance, 150);
        assert_eq!(
            (chance.r, chance.g, chance.b, chance.a),
            (0.14, 0.16, 0.20, 1.0)
        );
    }
}
