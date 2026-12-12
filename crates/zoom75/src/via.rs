//! VIA protocol 11 as implemented by the stock ZOOM75 Wireless firmware.
use crate::macros::{self, Macro};
use crate::usb::{Error, Port};
use serde::{Deserialize, Serialize};

pub const ROWS: usize = 6;
pub const COLS: usize = 16;
const CHUNK: usize = 28;
const RGB_MATRIX: u8 = 3;

pub type Layer = [[u16; COLS]; ROWS];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub brightness: u8,
    pub effect: u8,
    pub speed: u8,
    pub hue: u8,
    pub saturation: u8,
}

pub fn protocol_version(ch: &dyn Port) -> Result<u16, Error> {
    let r = ch.request(0x01, &[], 0)?;
    Ok(u16::from_be_bytes([r[1], r[2]]))
}

pub fn read_keymap(ch: &dyn Port) -> Result<Vec<Layer>, Error> {
    let layers = ch.request(0x11, &[], 0)?[1] as usize;
    let total = layers * ROWS * COLS * 2;
    let mut bytes = Vec::with_capacity(total);
    while bytes.len() < total {
        let n = CHUNK.min(total - bytes.len());
        let [hi, lo] = (bytes.len() as u16).to_be_bytes();
        bytes.extend_from_slice(&ch.request(0x12, &[hi, lo, n as u8], 3)?[4..4 + n]);
    }
    Ok(parse_keymap(&bytes))
}

fn parse_keymap(bytes: &[u8]) -> Vec<Layer> {
    bytes
        .chunks_exact(ROWS * COLS * 2)
        .map(|layer| {
            let mut out = Layer::default();
            for (i, k) in layer.chunks_exact(2).enumerate() {
                out[i / COLS][i % COLS] = u16::from_be_bytes([k[0], k[1]]);
            }
            out
        })
        .collect()
}

pub fn write_key(ch: &dyn Port, layer: u8, row: u8, col: u8, code: u16) -> Result<(), Error> {
    let [hi, lo] = code.to_be_bytes();
    ch.request(0x05, &[layer, row, col, hi, lo], 5).map(drop)
}

/// Changes the lighting at once. The keyboard forgets it on power-off unless [`save_rgb`] follows.
///
/// The keyboard ignores brightness and color while the lighting is off, so it is switched on first and off last.
pub fn write_rgb(ch: &dyn Port, v: Rgb) -> Result<(), Error> {
    let set = |id: u8, data: &[u8]| ch.request(0x07, &[&[RGB_MATRIX, id], data].concat(), 2).map(drop);
    if v.effect != 0 {
        set(2, &[v.effect])?;
    }
    set(1, &[v.brightness])?;
    set(3, &[v.speed])?;
    set(4, &[v.hue, v.saturation])?;
    if v.effect == 0 {
        set(2, &[0])?;
    }
    Ok(())
}

pub fn save_rgb(ch: &dyn Port) -> Result<(), Error> {
    ch.request(0x09, &[RGB_MATRIX], 1).map(drop)
}

fn macro_space(ch: &dyn Port) -> Result<(usize, usize), Error> {
    let count = ch.request(0x0C, &[], 0)?[1] as usize;
    let r = ch.request(0x0D, &[], 0)?;
    Ok((count, u16::from_be_bytes([r[1], r[2]]) as usize))
}

pub fn read_macros(ch: &dyn Port) -> Result<Vec<Macro>, Error> {
    let (count, size) = macro_space(ch)?;
    let mut bytes = Vec::with_capacity(size);
    while bytes.len() < size {
        let n = CHUNK.min(size - bytes.len());
        let [hi, lo] = (bytes.len() as u16).to_be_bytes();
        bytes.extend_from_slice(&ch.request(0x0E, &[hi, lo, n as u8], 3)?[4..4 + n]);
    }
    Ok(macros::decode(&bytes, count))
}

pub fn write_macros(ch: &dyn Port, list: &[Macro]) -> Result<(), Error> {
    let (count, size) = macro_space(ch)?;
    let bytes = macros::encode(list, count, size)?;
    for (i, chunk) in bytes.chunks(CHUNK).enumerate() {
        let [hi, lo] = ((i * CHUNK) as u16).to_be_bytes();
        ch.request(0x0F, &[&[hi, lo, chunk.len() as u8], chunk].concat(), 3)?;
    }
    Ok(())
}

pub fn read_rgb(ch: &dyn Port) -> Result<Rgb, Error> {
    let get = |id| ch.request(0x08, &[RGB_MATRIX, id], 2);
    let color = get(4)?;
    // The keyboard reports one less than it was given, which would dim it a step on every round trip.
    let brightness = match get(1)?[3] {
        0 => 0,
        b => b.saturating_add(1),
    };
    Ok(Rgb { brightness, effect: get(2)?[3], speed: get(3)?[3], hue: color[3], saturation: color[4] })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{macros::Step, sim::Sim};

    #[test]
    fn written_key_reads_back_and_leaves_its_neighbours_alone() {
        let sim = Sim::new();
        let mut expected = read_keymap(&sim).unwrap();
        write_key(&sim, 2, 3, 4, 0x7700).unwrap();
        expected[2][3][4] = 0x7700;
        assert_eq!(read_keymap(&sim).unwrap(), expected);
    }

    #[test]
    fn written_rgb_reads_back() {
        let sim = Sim::new();
        let v = Rgb { brightness: 90, effect: 13, speed: 40, hue: 170, saturation: 200 };
        write_rgb(&sim, v).unwrap();
        assert_eq!(read_rgb(&sim).unwrap(), v);
        let off = Rgb { brightness: 30, effect: 0, ..v };
        write_rgb(&sim, off).unwrap();
        assert_eq!(read_rgb(&sim).unwrap(), off);
    }

    #[test]
    fn written_macros_read_back_and_oversized_ones_change_nothing() {
        let sim = Sim::new();
        let mut list = read_macros(&sim).unwrap();
        list[3] = vec![Step::Text { text: "hello, this text is longer than one packet".into() }, Step::Delay { ms: 250 }, Step::Tap { code: 0x28 }];
        write_macros(&sim, &list).unwrap();
        assert_eq!(read_macros(&sim).unwrap(), list);
        let mut big = list.clone();
        big[0] = vec![Step::Text { text: "x".repeat(800) }];
        assert!(write_macros(&sim, &big).is_err());
        assert_eq!(read_macros(&sim).unwrap(), list);
    }

    #[test]
    fn keymap_bytes_are_layers_of_rows_of_big_endian_keycodes() {
        let mut bytes = vec![0u8; 2 * ROWS * COLS * 2];
        bytes[0..2].copy_from_slice(&[0x52, 0x21]);
        let second = ROWS * COLS * 2 + (COLS + 2) * 2;
        bytes[second + 1] = 0x2A;
        let layers = parse_keymap(&bytes);
        assert_eq!(layers.len(), 2);
        assert_eq!(layers[0][0][0], 0x5221);
        assert_eq!(layers[1][1][2], 0x2A);
    }
}
