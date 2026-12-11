//! Framing of the screen module's Bluetooth commands: `88 00 00 <len u32be> <xor> <opcode u16be> <body>`.

const MAGIC: u8 = 0x88;
const HEADER: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub opcode: u16,
    pub body: Vec<u8>,
}

pub fn encode(opcode: u16, body: &[u8]) -> Vec<u8> {
    let mut payload = opcode.to_be_bytes().to_vec();
    payload.extend_from_slice(body);
    let mut out = vec![MAGIC, 0, 0];
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.push(payload.iter().fold(0, |a, b| a ^ b));
    out.extend(payload);
    out
}

pub fn decode(raw: &[u8]) -> Option<Frame> {
    if raw.len() < HEADER + 2 || raw[0] != MAGIC {
        return None;
    }
    let len = u32::from_be_bytes(raw[3..7].try_into().ok()?) as usize;
    let payload = &raw[HEADER..raw.len().min(HEADER.checked_add(len)?)];
    let (op, body) = payload.split_first_chunk::<2>()?;
    Some(Frame { opcode: u16::from_be_bytes(*op), body: body.to_vec() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_request_matches_the_vendor_bytes() {
        assert_eq!(encode(0x0013, &[0]), [0x88, 0, 0, 0, 0, 0, 3, 0x13, 0, 0x13, 0]);
    }

    #[test]
    fn decodes_what_it_encodes_and_rejects_noise() {
        let f = decode(&encode(0x0014, &[1, 2])).unwrap();
        assert_eq!(f, Frame { opcode: 0x0014, body: vec![1, 2] });
        assert_eq!(decode(&[0x54, 0x0a]), None);
    }
}
