//! VIA protocol 11 macro buffer: macros end in NUL, and `01` starts a key or delay action.
use crate::usb::Error;
use serde::{Deserialize, Serialize};

const ACTION: u8 = 1;
const TAP: u8 = 1;
const DOWN: u8 = 2;
const UP: u8 = 3;
const DELAY: u8 = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Step {
    Text { text: String },
    Tap { code: u8 },
    Down { code: u8 },
    Up { code: u8 },
    Delay { ms: u32 },
}

pub type Macro = Vec<Step>;

pub fn decode(bytes: &[u8], count: usize) -> Vec<Macro> {
    let mut out: Vec<Macro> = Vec::with_capacity(count);
    let mut it = bytes.iter().copied();
    while out.len() < count {
        let mut steps = Macro::new();
        while let Some(b) = it.next().filter(|b| *b != 0) {
            if b != ACTION {
                match steps.last_mut() {
                    Some(Step::Text { text }) => text.push(b as char),
                    _ => steps.push(Step::Text { text: (b as char).to_string() }),
                }
                continue;
            }
            match (it.next(), &mut it) {
                (Some(TAP), it) => steps.extend(it.next().map(|code| Step::Tap { code })),
                (Some(DOWN), it) => steps.extend(it.next().map(|code| Step::Down { code })),
                (Some(UP), it) => steps.extend(it.next().map(|code| Step::Up { code })),
                (Some(DELAY), it) => {
                    let digits: String = it.take_while(|b| *b != b'|').map(char::from).collect();
                    steps.extend(digits.parse().ok().map(|ms| Step::Delay { ms }));
                }
                _ => {}
            }
        }
        out.push(steps);
    }
    out
}

pub fn encode(list: &[Macro], count: usize, size: usize) -> Result<Vec<u8>, Error> {
    if list.len() > count {
        return Err(Error::BadMacro(format!("{} macros, room for {count}", list.len())));
    }
    let mut out = Vec::with_capacity(size);
    for m in list {
        for step in m {
            match step {
                Step::Text { text } => match text.bytes().find(|b| !matches!(b, b'\t' | b'\n' | 0x20..=0x7E)) {
                    Some(b) => return Err(Error::BadMacro(format!("byte {b:#04x} in text"))),
                    None => out.extend(text.bytes()),
                },
                Step::Tap { code } => out.extend([ACTION, TAP, *code]),
                Step::Down { code } => out.extend([ACTION, DOWN, *code]),
                Step::Up { code } => out.extend([ACTION, UP, *code]),
                Step::Delay { ms } => {
                    out.extend([ACTION, DELAY]);
                    out.extend(ms.to_string().bytes());
                    out.push(b'|');
                }
            }
        }
        out.push(0);
    }
    if out.len() > size {
        return Err(Error::BadMacro(format!("{} bytes, room for {size}", out.len())));
    }
    out.resize(size, 0);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_vendor_layout() {
        let bytes = b"hi\x01\x02\xe0\x01\x01\x06\x01\x03\xe0\x00\x01\x04250|\x00\x00";
        let got = decode(bytes, 3);
        assert_eq!(got[0], [Step::Text { text: "hi".into() }, Step::Down { code: 0xE0 }, Step::Tap { code: 6 }, Step::Up { code: 0xE0 }]);
        assert_eq!(got[1], [Step::Delay { ms: 250 }]);
        assert_eq!(got[2], []);
        assert_eq!(&encode(&got, 3, bytes.len()).unwrap(), bytes);
    }

    #[test]
    fn refuses_text_the_keyboard_cannot_type() {
        assert!(encode(&[vec![Step::Text { text: "あ".into() }]], 1, 100).is_err());
    }
}
