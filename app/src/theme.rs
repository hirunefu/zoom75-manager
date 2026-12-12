//! Every value of the app's look that the person can turn, and the colors derived from them.
use gpui::{Font, FontFallbacks, FontFeatures, FontStyle, FontWeight, Hsla, Rgba, SpringConfig};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// OKLCH: lightness, chroma, hue.
pub type Color = [f64; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Corner,
    Center,
}

/// Lengths are in pixels, and `light` in degrees. The JSON names are what people's saved themes use.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tokens {
    pub desk: Color,
    pub case: Color,
    pub alpha: Color,
    pub alpha_ink: Color,
    #[serde(rename = "mod")]
    pub modifier: Color,
    pub mod_ink: Color,
    pub accent: Color,
    pub accent_ink: Color,
    pub gap: f64,
    pub radius: f64,
    pub skirt: f64,
    pub dish: f64,
    pub shadow: f64,
    pub light: f64,
    pub bezel: f64,
    pub legend_font: String,
    pub legend_size: f64,
    pub legend_weight: f64,
    pub legend_place: Place,
    pub ui_font: String,
    pub ui_size: f64,
    pub ui_radius: f64,
    pub density: f64,
    pub contrast: f64,
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
    pub travel: f64,
    pub stagger: f64,
}

pub const SANS: &str = "Gen Interface JP";
/// The name its file gives it.
pub const MONO: &str = "Martian Mono SemiExpanded";

impl Default for Tokens {
    fn default() -> Self {
        Self {
            desk: [0.885, 0.012, 215.],
            case: [0.36, 0.028, 235.],
            alpha: [0.955, 0.012, 85.],
            alpha_ink: [0.33, 0.03, 235.],
            modifier: [0.52, 0.045, 225.],
            mod_ink: [0.97, 0.01, 85.],
            accent: [0.66, 0.19, 38.],
            accent_ink: [0.2, 0.04, 40.],
            gap: 3.,
            radius: 7.,
            skirt: 7.,
            dish: 0.35,
            shadow: 0.45,
            light: 170.,
            bezel: 18.,
            legend_font: SANS.into(),
            legend_size: 15.,
            legend_weight: 600.,
            legend_place: Place::Corner,
            ui_font: SANS.into(),
            ui_size: 13.5,
            ui_radius: 8.,
            density: 1.,
            contrast: 0.74,
            stiffness: 520.,
            damping: 26.,
            mass: 1.,
            travel: 4.,
            stagger: 6.,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Colorway {
    pub name: String,
    pub tokens: Tokens,
}

/// Colorways, the way keycap sets are sold. The app is painted from the same eight colors as the keys.
pub static COLORWAYS: LazyLock<Vec<Colorway>> = LazyLock::new(|| {
    let way = |name: &str, [desk, case, alpha, alpha_ink, modifier, mod_ink, accent, accent_ink]: [Color; 8], shape: Tokens| Colorway {
        name: name.into(),
        tokens: Tokens { desk, case, alpha, alpha_ink, modifier, mod_ink, accent, accent_ink, ..shape },
    };
    let shape = Tokens::default;
    vec![
        Colorway { name: "Persimmon".into(), tokens: shape() },
        way(
            "Night Ferry",
            [[0.21, 0.03, 250.], [0.14, 0.02, 250.], [0.33, 0.04, 248.], [0.9, 0.04, 200.], [0.26, 0.04, 250.], [0.78, 0.07, 205.], [0.84, 0.16, 95.], [0.24, 0.05, 80.]],
            shape(),
        ),
        way(
            "Matcha",
            [[0.83, 0.045, 125.], [0.93, 0.02, 110.], [0.95, 0.025, 115.], [0.36, 0.07, 140.], [0.5, 0.085, 140.], [0.96, 0.03, 115.], [0.36, 0.075, 145.], [0.94, 0.06, 115.]],
            shape(),
        ),
        way(
            "Sakura Milk",
            [[0.92, 0.028, 5.], [0.975, 0.008, 10.], [0.985, 0.006, 40.], [0.46, 0.08, 5.], [0.84, 0.075, 5.], [0.38, 0.1, 5.], [0.56, 0.17, 8.], [0.985, 0.01, 10.]],
            Tokens { radius: 11., dish: 0.22, shadow: 0.25, ..shape() },
        ),
        way(
            "Phosphor",
            [[0.16, 0.015, 150.], [0.1, 0.01, 150.], [0.21, 0.02, 150.], [0.86, 0.19, 148.], [0.16, 0.02, 150.], [0.68, 0.15, 148.], [0.86, 0.2, 148.], [0.16, 0.03, 150.]],
            Tokens {
                radius: 3.,
                dish: 0.15,
                skirt: 5.,
                legend_font: MONO.into(),
                legend_size: 11.5,
                legend_weight: 500.,
                legend_place: Place::Center,
                ui_font: MONO.into(),
                ui_size: 12.,
                ui_radius: 2.,
                ..shape()
            },
        ),
        way(
            "Showa",
            [[0.72, 0.03, 80.], [0.82, 0.025, 85.], [0.87, 0.022, 85.], [0.28, 0.02, 60.], [0.66, 0.02, 75.], [0.24, 0.02, 60.], [0.47, 0.13, 255.], [0.96, 0.015, 85.]],
            Tokens { radius: 5., skirt: 9., dish: 0.6, ..shape() },
        ),
    ]
});

/// Linear sRGB, which may leave 0..1 when the screen cannot show the color.
fn linear([l, c, h]: Color) -> [f64; 3] {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let x = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let y = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let z = (l - 0.0894841775 * a - 1.291485548 * b).powi(3);
    [
        4.0767416621 * x - 3.3077115913 * y + 0.2309699292 * z,
        -1.2684380046 * x + 2.6097574011 * y - 0.3413193965 * z,
        -0.0041960863 * x - 0.7034186147 * y + 1.707614701 * z,
    ]
}

pub fn color(c: Color, alpha: f64) -> Hsla {
    let [r, g, b] = linear(c).map(|v| {
        let v = v.clamp(0., 1.);
        (if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1. / 2.4) - 0.055 }) as f32
    });
    Rgba { r, g, b, a: alpha as f32 }.into()
}

pub fn lighter([l, c, h]: Color, by: f64) -> Color {
    [(l + by).clamp(0., 1.), c, h]
}

/// `part` of `a` in `b`, through OKLab.
pub fn mix(a: Color, b: Color, part: f64) -> Color {
    let lab = |[l, c, h]: Color| [l, c * h.to_radians().cos(), c * h.to_radians().sin()];
    let (a, b) = (lab(a), lab(b));
    let [l, x, y] = std::array::from_fn(|i| a[i] * part + b[i] * (1. - part));
    [l, x.hypot(y), y.atan2(x).to_degrees().rem_euclid(360.)]
}

/// WCAG contrast ratio.
pub fn contrast(a: Color, b: Color) -> f64 {
    let luminance = |c| {
        let [r, g, b] = linear(c).map(|v| v.clamp(0., 1.));
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The colors of everything that is not a key.
#[derive(Debug, Clone, Copy)]
pub struct Paint {
    pub ink_base: Color,
    pub field_base: Color,
    pub desk: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub line: Hsla,
    pub panel: Hsla,
    pub field: Hsla,
    pub accent: Hsla,
    pub accent_ink: Hsla,
}

impl Tokens {
    pub fn paint(&self) -> Paint {
        let [l, c, h] = self.desk;
        let dark = l < 0.6;
        let ink = if dark { [0.96, c * 0.4, h] } else { [0.22, (c * 1.6).min(0.03), h] };
        let field = [(l + if dark { -0.04 } else { -0.035 }).max(0.), c, h];
        Paint {
            ink_base: ink,
            field_base: field,
            desk: color(self.desk, 1.),
            ink: color(ink, 1.),
            muted: color(ink, self.contrast),
            line: color(ink, 0.16),
            panel: color([(l + if dark { 0.045 } else { 0.05 }).min(1.), c * 0.8, h], 1.),
            field: color(field, 1.),
            accent: color(self.accent, 1.),
            accent_ink: color(self.accent_ink, 1.),
        }
    }

    pub fn spring(&self) -> SpringConfig {
        SpringConfig::new(self.stiffness as f32, self.damping as f32, self.mass as f32)
    }

    /// Returns whether the text was a usable theme, which may name only some of the values.
    pub fn paste(&mut self, text: &str) -> bool {
        let Ok(serde_json::Value::Object(new)) = serde_json::from_str(text) else { return false };
        let Ok(serde_json::Value::Object(mut all)) = serde_json::to_value(&*self) else { return false };
        // Themes from version 1.0.0 carry a "css" value, which this version has no use for.
        if new.is_empty() || new.keys().any(|k| k != "css" && !all.contains_key(k)) {
            return false;
        }
        all.extend(new);
        match serde_json::from_value::<Tokens>(all.into()) {
            Ok(t) => *self = t.current(),
            Err(_) => return false,
        }
        true
    }

    /// Themes made before the app's font changed name fonts it no longer has.
    fn current(mut self) -> Self {
        for font in [&mut self.legend_font, &mut self.ui_font] {
            match font.as_str() {
                "Hanken Grotesk Variable" => *font = SANS.into(),
                "Martian Mono Variable" => *font = MONO.into(),
                _ => {}
            }
        }
        // The fonts come in whole hundreds.
        self.legend_weight = (self.legend_weight / 100.).round() * 100.;
        self
    }
}

/// `family`, with Japanese from Windows' fonts where it has none. GPUI looks for these only among the installed fonts,
/// so the app's own font must not be one: an installed copy of it would be drawn with the wrong glyphs.
pub fn font(family: &str, weight: f64) -> Font {
    Font {
        family: family.to_owned().into(),
        features: FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])),
        fallbacks: Some(FontFallbacks::from_fonts(["Noto Sans JP", "BIZ UDPGothic", "Yu Gothic UI"].map(String::from).into())),
        weight: FontWeight(weight as f32),
        style: FontStyle::Normal,
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Prefs {
    tokens: Option<Tokens>,
    name: Option<String>,
    mine: Vec<Colorway>,
}

pub struct Theme {
    pub t: Tokens,
    pub name: String,
    pub mine: Vec<Colorway>,
    /// While true, the app shows the colorway as it was before the changes.
    pub comparing: bool,
    past: Vec<Tokens>,
    future: Vec<Tokens>,
}

impl Theme {
    pub fn load(saved: serde_json::Value) -> Self {
        let p: Prefs = serde_json::from_value(saved).unwrap_or_default();
        Self {
            t: p.tokens.unwrap_or_default().current(),
            name: p.name.unwrap_or_else(|| COLORWAYS[0].name.clone()),
            mine: p.mine.into_iter().map(|m| Colorway { tokens: m.tokens.current(), ..m }).collect(),
            comparing: false,
            past: vec![],
            future: vec![],
        }
    }

    pub fn saved(&self) -> serde_json::Value {
        serde_json::to_value(Prefs { tokens: Some(self.t.clone()), name: Some(self.name.clone()), mine: self.mine.clone() }).unwrap_or_default()
    }

    /// The colorway the current look started from.
    pub fn base(&self) -> &Tokens {
        COLORWAYS.iter().chain(&self.mine).find(|c| c.name == self.name).map_or(&COLORWAYS[0].tokens, |c| &c.tokens)
    }

    pub fn changed(&self) -> bool {
        self.t != *self.base()
    }

    pub fn shown(&self) -> &Tokens {
        if self.comparing { self.base() } else { &self.t }
    }

    /// Call before a change so it can be undone.
    pub fn mark(&mut self) {
        if self.past.last() != Some(&self.t) {
            self.past.push(self.t.clone());
        }
        self.future.clear();
    }

    pub fn step(&mut self, back: bool) {
        let (from, to) = if back { (&mut self.past, &mut self.future) } else { (&mut self.future, &mut self.past) };
        while let Some(next) = from.pop() {
            if next != self.t {
                to.push(std::mem::replace(&mut self.t, next));
                return;
            }
        }
    }

    pub fn wear(&mut self, way: &Colorway) {
        self.mark();
        self.t = way.tokens.clone();
        self.name = way.name.clone();
    }

    pub fn keep(&mut self, name: String) {
        self.mine.retain(|m| m.name != name);
        self.mine.push(Colorway { name: name.clone(), tokens: self.t.clone() });
        self.name = name;
    }

    pub fn discard(&mut self, name: &str) {
        self.mine.retain(|m| m.name != name);
        if self.name == name {
            self.name = COLORWAYS[0].name.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_match_css() {
        let [r, g, b] = linear([0.6279553606, 0.2576833077, 29.2338851923]);
        assert!((r - 1.).abs() < 1e-3 && g.abs() < 1e-3 && b.abs() < 1e-3, "{r} {g} {b}");
        assert!((contrast([1., 0., 0.], [0., 0., 0.]) - 21.).abs() < 0.01);
        assert!((mix([1., 0., 0.], [0., 0., 0.], 0.25)[0] - 0.25).abs() < 1e-9);
    }

    #[test]
    fn a_theme_saved_by_version_1_0_0_loads_with_the_new_font() {
        let old = serde_json::json!({"name": "Matcha", "mine": [{"name": "私の", "tokens": {"gap": 5}}],
            "tokens": {"css": "", "gap": 4.5, "mod": [0.1, 0.2, 3], "legendFont": "Hanken Grotesk Variable", "uiFont": "Bahnschrift"}});
        let theme = Theme::load(old);
        assert_eq!((theme.t.gap, theme.t.modifier, theme.t.legend_font.as_str(), theme.t.ui_font.as_str()), (4.5, [0.1, 0.2, 3.], SANS, "Bahnschrift"));
        assert_eq!((theme.name.as_str(), theme.mine[0].tokens.gap), ("Matcha", 5.));
        assert_eq!(Theme::load(theme.saved()).t, theme.t);
    }

    #[test]
    fn pasting_takes_part_of_a_theme_and_refuses_anything_else() {
        let mut t = Tokens::default();
        assert!(t.paste(r#"{"gap": 9, "css": ""}"#));
        assert_eq!(t.gap, 9.);
        let before = t.clone();
        for bad in ["", "[]", "{}", r#"{"gap": "wide"}"#, r#"{"nothing": 1}"#] {
            assert!(!t.paste(bad), "{bad}");
        }
        assert_eq!(t, before);
    }

    #[test]
    fn undo_and_redo_walk_the_marked_looks() {
        let mut theme = Theme::load(serde_json::Value::Null);
        theme.mark();
        theme.t.gap = 8.;
        theme.step(true);
        assert_eq!(theme.t.gap, 3.);
        theme.step(false);
        assert_eq!(theme.t.gap, 8.);
    }
}
