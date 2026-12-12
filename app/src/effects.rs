//! What each lighting effect looks like, for the preview only.
use crate::layout::{HEIGHT, KEYS, Key, Kind, WIDTH};
use std::f32::consts::TAU;
use zoom75::via::Rgb;

/// In the order of QMK's RGB Matrix, which this keyboard's VIA definition points to.
#[rustfmt::skip]
pub const EFFECTS: [&str; 42] = [
    "消灯", "単色", "修飾キーを色分け", "縦グラデーション", "横グラデーション", "呼吸", "彩度の帯", "明るさの帯", "彩度の風車", "明るさの風車", "彩度のらせん", "明るさのらせん",
    "全体の色めぐり", "左右の虹", "上下の虹", "中心から広がる虹", "2点から広がる虹", "虹のくさび", "回る虹", "虹のらせん", "2つの灯台", "虹の灯台", "虹の風車", "雨粒", "カラフルな雨粒",
    "色相の呼吸", "色相の振り子", "色相の波", "打鍵ヒートマップ", "デジタルレイン", "押したキー（単純）", "押したキー", "広く反応", "広く反応（重ね）", "十字に反応", "十字に反応（重ね）",
    "放射に反応", "放射に反応（重ね）", "虹の波紋", "虹の波紋（重ね）", "単色の波紋", "単色の波紋（重ね）",
];

pub fn reacts(effect: u8) -> bool {
    effect == 28 || effect >= 30
}

/// Whether the picture stays still between key presses.
pub fn still(effect: u8) -> bool {
    effect <= 4
}

#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub x: f32,
    pub y: f32,
    /// Seconds on the same clock as [`lights`].
    pub at: f32,
}

fn wrap(n: f32) -> f32 {
    n.rem_euclid(1.)
}

fn noise(n: f32) -> f32 {
    wrap(((n as f64).sin() * 43758.5453).rem_euclid(1.) as f32)
}

/// Hue, saturation and value (0..1) of one point.
fn shade(effect: u8, x: f32, y: f32, t: f32, hue: f32, sat: f32, modifier: bool, hits: &[Hit]) -> (f32, f32, f32) {
    let (nx, ny) = (x / WIDTH, y / HEIGHT);
    let (mx, my) = (WIDTH / 2., HEIGHT / 2.);
    let angle = (y - my).atan2(x - mx) / TAU;
    let dist = (x - mx).hypot(y - my) / mx;
    let pulse = 0.5 - 0.5 * (t * 2.).cos();
    match effect {
        0 => return (0., 0., 0.),
        1 => return (hue, sat, 1.),
        2 => return (if modifier { hue + 0.25 } else { hue }, sat, 1.),
        3 => return (hue + ny * 0.5, sat, 1.),
        4 => return (hue + nx * 0.5, sat, 1.),
        5 => return (hue, sat, pulse),
        6 => return (hue, sat * wrap(nx - t * 0.4), 1.),
        7 => return (hue, sat, wrap(nx - t * 0.4)),
        8 => return (hue, sat * wrap(angle * 3. - t * 0.4), 1.),
        9 => return (hue, sat, wrap(angle * 3. - t * 0.4)),
        10 => return (hue, sat * wrap(angle + dist - t * 0.4), 1.),
        11 => return (hue, sat, wrap(angle + dist - t * 0.4)),
        12 => return (t * 0.2, sat, 1.),
        13 => return (nx - t * 0.25, sat, 1.),
        14 => return (ny - t * 0.25, sat, 1.),
        15 | 16 => return (dist - t * 0.25, sat, 1.),
        17 => return (nx + (ny - 0.5).abs() - t * 0.3, sat, 1.),
        18 | 21 | 22 => return (angle + t * 0.2, sat, 1.),
        19 => return (angle + dist - t * 0.25, sat, 1.),
        20 => return (hue + if ((angle + t * 0.15) * TAU).cos() > 0. { 0.25 } else { 0. }, sat, 1.),
        23 | 24 => {
            let drop = noise(x * 12.9 + y * 78.2 + (t * 1.2 + noise(x * 7.3 + y * 3.1)).floor() * 37.7);
            let colorful = effect == 24;
            return if drop > 0.8 {
                (if colorful { wrap(drop * 31.) } else { hue + 0.5 }, sat, 1.)
            } else {
                (hue, sat, if colorful { 0.12 } else { 1. })
            };
        }
        25 => return (hue + pulse * 0.08, sat, 1.),
        26 => return (hue + t.sin() * nx * 0.1, sat, 1.),
        27 => return (hue + (nx * 6. - t * 2.).sin() * 0.05, sat, 1.),
        29 => return (0.36, 1., (1. - wrap(t * 0.7 + noise(x.floor() * 9.17) - ny * 0.8) * 1.8).max(0.)),
        _ => {}
    }
    let mut v: f32 = 0.;
    for h in hits {
        let age = t - h.at;
        let d = (x - h.x).hypot(y - h.y);
        let reach = |r: f32| (1. - d / r).max(0.);
        let shape = match effect {
            38.. => (1. - (d - age * 9.).abs()).max(0.),
            36.. => reach(6.),
            34.. => f32::from((x - h.x).abs().min((y - h.y).abs()) < 0.6),
            32.. | 28 => reach(2.2),
            _ => reach(0.8),
        };
        v = v.max((1. - age * 1.4).max(0.) * shape);
    }
    match effect {
        28 => (0.66 * (1. - v), 1., v),
        38 | 39 => (hue + v * 0.5, sat, v),
        _ => (hue, sat, v),
    }
}

/// Hue, saturation and strength (0..1) under each key that is lit.
pub fn lights(rgb: Rgb, seconds: f32, hits: &[Hit]) -> impl Iterator<Item = (&'static Key, f32, f32, f32)> {
    let t = seconds * (0.2 + rgb.speed as f32 / 127.);
    let aged: Vec<Hit> = hits.iter().map(|h| Hit { at: t - (seconds - h.at), ..*h }).collect();
    KEYS.iter().filter_map(move |k| {
        let (h, s, v) = shade(rgb.effect, k.x + k.w / 2., k.y + 0.5, t, rgb.hue as f32 / 255., rgb.saturation as f32 / 255., k.kind != Kind::Alpha, &aged);
        let lit = v * rgb.brightness as f32 / 255.;
        (lit >= 0.01).then(|| (k, wrap(h), s, lit))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_effect_gives_colors_in_range() {
        let hits = [Hit { x: 3., y: 2., at: 4.8 }];
        for effect in 0..EFFECTS.len() as u8 {
            let rgb = Rgb { brightness: 255, effect, speed: 127, hue: 200, saturation: 255 };
            for (_, h, s, v) in lights(rgb, 5., &hits) {
                assert!((0. ..=1.).contains(&h) && (0. ..=1.).contains(&s) && (0. ..=1.).contains(&v), "effect {effect}: {h} {s} {v}");
            }
        }
        assert_eq!(lights(Rgb { brightness: 255, effect: 0, speed: 0, hue: 0, saturation: 0 }, 5., &hits).count(), 0);
    }
}
