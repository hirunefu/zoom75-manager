//! The ANSI arrangement this keyboard reports (layout options 0), in key units from the top-left key.
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spot {
    pub row: u8,
    pub col: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct Key {
    pub spot: Spot,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Alpha,
    Mod,
    Accent,
}

pub const WIDTH: f32 = 16.;
pub const HEIGHT: f32 = 6.25;
/// The 2U screen module: it takes the place of F13 and the knob.
pub const SCREEN: (f32, f32, f32) = (14., 0., 2.);

/// F13 and the knob's three keys. The screen replaces them, but saved keyboards still carry them.
pub const COVERED: [Spot; 4] = [Spot { row: 0, col: 13 }, Spot { row: 0, col: 15 }, Spot { row: 1, col: 15 }, Spot { row: 4, col: 14 }];

fn kind(row: u8, col: u8) -> Kind {
    match (row, col) {
        (0, 0) | (3, 12) => Kind::Accent,
        (0, 5..=8) | (1, 14) | (2, 0 | 14) | (3, 0 | 13 | 14) | (4, 0 | 12 | 13) | (5, 0..=2 | 10..=14) => Kind::Mod,
        _ => Kind::Alpha,
    }
}

pub static KEYS: LazyLock<Vec<Key>> = LazyLock::new(|| {
    let mut keys = vec![];
    // Each part is row, column, width, and the gap before it.
    let mut run = |y: f32, parts: Vec<(u8, u8, f32, f32)>| {
        let mut x = 0.;
        for (row, col, w, gap) in parts {
            x += gap;
            keys.push(Key { spot: Spot { row, col }, x, y, w, kind: kind(row, col) });
            x += w;
        }
    };
    let cells = |row: u8, cols: std::ops::RangeInclusive<u8>, gap: f32| {
        let first = *cols.start();
        cols.map(move |col| (row, col, 1., if col == first { gap } else { 0. })).collect::<Vec<_>>()
    };
    run(0., [cells(0, 0..=0, 0.), cells(0, 1..=4, 0.25), cells(0, 5..=8, 0.25), cells(0, 9..=12, 0.25)].concat());
    run(1.25, [cells(1, 0..=12, 0.), vec![(3, 13, 2., 0.), (1, 14, 1., 0.)]].concat());
    run(2.25, [vec![(2, 0, 1.5, 0.)], cells(2, 1..=12, 0.), vec![(2, 13, 1.5, 0.), (2, 14, 1., 0.)]].concat());
    run(3.25, [vec![(3, 0, 1.75, 0.)], cells(3, 1..=11, 0.), vec![(3, 12, 2.25, 0.), (3, 14, 1., 0.)]].concat());
    run(4.25, [vec![(4, 0, 2.25, 0.)], cells(4, 2..=11, 0.), vec![(4, 12, 1.75, 0.), (4, 13, 1., 0.)]].concat());
    run(
        5.25,
        [(0..3).map(|c| (5, c, 1.25, 0.)).collect(), vec![(5, 3, 6.25, 0.), (5, 10, 1.25, 0.), (5, 11, 1.25, 0.), (5, 12, 1., 0.5)], cells(5, 13..=14, 0.)].concat(),
    );
    keys
});

/// The nearest key in a direction.
pub fn beside(from: Spot, dx: f32, dy: f32) -> Option<Spot> {
    let from = KEYS.iter().find(|k| k.spot == from)?;
    let score = |k: &Key| {
        let (x, y) = (k.x + k.w / 2. - from.x - from.w / 2., k.y - from.y);
        let ahead = x * dx + y * dy;
        (ahead > 0.4).then(|| ahead + 3. * (x * dy + y * dx).abs())
    };
    KEYS.iter().filter_map(|k| Some((score(k)?, k.spot))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, s)| s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_end_at_the_right_edge_and_no_key_appears_twice() {
        for y in [1.25, 2.25, 3.25, 5.25] {
            let end = KEYS.iter().filter(|k| k.y == y).map(|k| k.x + k.w).fold(0., f32::max);
            assert_eq!(end, WIDTH, "row at {y}");
        }
        let mut spots: Vec<_> = KEYS.iter().map(|k| (k.spot.row, k.spot.col)).collect();
        spots.sort();
        spots.dedup();
        assert_eq!(spots.len(), KEYS.len());
    }

    #[test]
    fn arrows_move_to_the_neighbour() {
        let a = Spot { row: 3, col: 1 };
        assert_eq!(beside(a, 1., 0.), Some(Spot { row: 3, col: 2 }));
        assert_eq!(beside(a, -1., 0.), Some(Spot { row: 3, col: 0 }));
        assert_eq!(beside(Spot { row: 0, col: 0 }, 0., -1.), None);
    }
}
