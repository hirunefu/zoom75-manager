//! A ZOOM75 in memory. It answers the VIA commands this crate sends, so tests and UI work never touch the keyboard.
use crate::usb::{Error, PACKET, Port};
use crate::via::{COLS, ROWS};
use std::{cell::RefCell, collections::VecDeque};

const LAYERS: usize = 6;
const MACRO_COUNT: u8 = 16;
const MACRO_BYTES: usize = 701;

struct Memory {
    keys: Vec<u8>,
    macros: Vec<u8>,
    rgb: [[u8; 2]; 5],
    replies: VecDeque<[u8; PACKET]>,
}

pub struct Sim(RefCell<Memory>);

impl Sim {
    /// Starts with layers 0 and 1 of the stock keymap.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let mut keys: Vec<u8> = STOCK.iter().flat_map(|k| k.to_be_bytes()).collect();
        while keys.len() < LAYERS * ROWS * COLS * 2 {
            keys.extend([0, 1]);
        }
        let rgb = [[0; 2], [255, 0], [0; 2], [127, 0], [0, 255]];
        Self(RefCell::new(Memory { keys, macros: vec![0; MACRO_BYTES], rgb, replies: VecDeque::new() }))
    }
}

impl Port for Sim {
    fn send(&self, p: &[u8; PACKET]) -> Result<(), Error> {
        let m = &mut *self.0.borrow_mut();
        let mut r = *p;
        let at = u16::from_be_bytes([p[1], p[2]]) as usize;
        let n = p[3] as usize;
        match p[0] {
            0x01 => r[2] = 11,
            0x05 => {
                let i = ((p[1] as usize * ROWS + p[2] as usize) * COLS + p[3] as usize) * 2;
                m.keys[i..i + 2].copy_from_slice(&p[4..6]);
            }
            0x07 => match p[2] {
                // As measured on the keyboard: off ignores these two, and brightness loses a step.
                1 | 4 if m.rgb[2][0] == 0 => {}
                1 => m.rgb[1][0] = p[3].saturating_sub(1),
                id => m.rgb[id as usize].copy_from_slice(&p[3..5]),
            },
            0x08 => r[3..5].copy_from_slice(&m.rgb[p[2] as usize]),
            0x09 | 0x1C => {}
            0x0C => r[1] = MACRO_COUNT,
            0x0D => r[1..3].copy_from_slice(&(MACRO_BYTES as u16).to_be_bytes()),
            0x0E => r[4..4 + n].copy_from_slice(&m.macros[at..at + n]),
            0x0F => m.macros[at..at + n].copy_from_slice(&p[4..4 + n]),
            0x11 => r[1] = LAYERS as u8,
            0x12 => r[4..4 + n].copy_from_slice(&m.keys[at..at + n]),
            _ => r[0] = 0xFF,
        }
        m.replies.push_back(r);
        Ok(())
    }

    fn receive(&self, _timeout_ms: i32) -> Result<Option<[u8; PACKET]>, Error> {
        Ok(self.0.borrow_mut().replies.pop_front())
    }
}

#[rustfmt::skip]
const STOCK: [u16; 2 * ROWS * COLS] = [
    0x0029, 0x003a, 0x003b, 0x003c, 0x003d, 0x003e, 0x003f, 0x0040, 0x0041, 0x0042, 0x0043, 0x0044, 0x0045, 0x0068, 0x004a, 0x00aa,
    0x0035, 0x001e, 0x001f, 0x0020, 0x0021, 0x0022, 0x0023, 0x0024, 0x0025, 0x0026, 0x0027, 0x002d, 0x002e, 0x002a, 0x004c, 0x00a9,
    0x002b, 0x0014, 0x001a, 0x0008, 0x0015, 0x0017, 0x001c, 0x0018, 0x000c, 0x0012, 0x0013, 0x002f, 0x0030, 0x0031, 0x004b, 0x0000,
    0x0039, 0x0004, 0x0016, 0x0007, 0x0009, 0x000a, 0x000b, 0x000d, 0x000e, 0x000f, 0x0033, 0x0034, 0x0028, 0x002a, 0x004e, 0x0000,
    0x00e1, 0x00e1, 0x001d, 0x001b, 0x0006, 0x0019, 0x0005, 0x0011, 0x0010, 0x0036, 0x0037, 0x0038, 0x00e5, 0x0052, 0x00a8, 0x0000,
    0x00e0, 0x00e3, 0x00e2, 0x002c, 0x0000, 0x0000, 0x002c, 0x002c, 0x0000, 0x0000, 0x00e6, 0x5221, 0x0050, 0x0051, 0x004f, 0x0000,
    0x0001, 0x00be, 0x00bd, 0x7f00, 0x7f01, 0x0001, 0x0001, 0x00ac, 0x00ae, 0x00ab, 0x00a8, 0x00aa, 0x00a9, 0x0001, 0x0001, 0x0001,
    0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x7f0e, 0x0001,
    0x0001, 0x7f04, 0x7f05, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x7823, 0x7825, 0x7821, 0x7820, 0x7f0f, 0x0000,
    0x7f07, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x7824, 0x7826, 0x0001, 0x0001, 0x7f10, 0x0000,
    0x0001, 0x0001, 0x7f09, 0x7f0a, 0x7f0b, 0x7f0d, 0x0001, 0x0001, 0x0001, 0x0001, 0x0001, 0x7f06, 0x5222, 0x7827, 0x0001, 0x0000,
    0x0001, 0x7f0c, 0x0001, 0x7f08, 0x0000, 0x0000, 0x7f08, 0x7f08, 0x0000, 0x0000, 0x0001, 0x0001, 0x782a, 0x7828, 0x7829, 0x0000,
];
