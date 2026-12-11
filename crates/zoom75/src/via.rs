//! VIA protocol 11 as implemented by the stock ZOOM75 Wireless firmware.
use crate::usb::{Channel, Error};

pub const ROWS: usize = 6;
pub const COLS: usize = 16;
const CHUNK: usize = 28;
const RGB_MATRIX: u8 = 3;

pub type Layer = [[u16; COLS]; ROWS];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub brightness: u8,
    pub effect: u8,
    pub speed: u8,
    pub hue: u8,
    pub saturation: u8,
}

pub fn protocol_version(ch: &Channel) -> Result<u16, Error> {
    let r = ch.request(0x01, &[], 0)?;
    Ok(u16::from_be_bytes([r[1], r[2]]))
}

pub fn read_keymap(ch: &Channel) -> Result<Vec<Layer>, Error> {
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

pub fn read_rgb(ch: &Channel) -> Result<Rgb, Error> {
    let get = |id| ch.request(0x08, &[RGB_MATRIX, id], 2);
    let color = get(4)?;
    Ok(Rgb { brightness: get(1)?[3], effect: get(2)?[3], speed: get(3)?[3], hue: color[3], saturation: color[4] })
}

#[cfg(test)]
mod tests {
    use super::*;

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
