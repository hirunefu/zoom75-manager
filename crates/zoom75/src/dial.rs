//! Sending pictures to the screen module over Bluetooth. Formats follow craigsblackie/zoom75-linux (MIT).
use crate::ble_frame::{Frame, encode};
use std::{future::Future, time::Duration};

pub const WIDTH: u16 = 320;
pub const HEIGHT: u16 = 172;
/// One frame: RGB565, big-endian, row by row from the top left.
pub const FRAME_LEN: usize = WIDTH as usize * HEIGHT as usize * 2;
pub const MAX_FRAMES: usize = 9;

const BLOCK: usize = 4096;
const CHUNK: usize = 243;
const KEY: [u8; 4] = [0, 0xFF, 0xFF, 0xFF];
const REPLY: Duration = Duration::from_secs(6);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error("the picture must be 1 to {MAX_FRAMES} frames of {FRAME_LEN} bytes")]
    BadPicture,
    #[error("the screen module was not found over Bluetooth")]
    NotFound,
    #[error("Bluetooth failed: {0}")]
    Link(String),
    #[error("the screen did not answer ({0})")]
    Silent(&'static str),
    #[error("the screen refused the picture ({0}, code {1})")]
    Refused(&'static str, u8),
}

/// The screen module's Bluetooth connection.
pub trait Link {
    fn command(&mut self, data: &[u8]) -> impl Future<Output = Result<(), Error>> + Send;
    fn bulk(&mut self, data: &[u8]) -> impl Future<Output = Result<(), Error>> + Send;
    /// The next reply, or `None` when none comes in time.
    fn reply(&mut self, within: Duration) -> impl Future<Output = Result<Option<Frame>, Error>> + Send;
}

/// `speed` runs from 1 (slow) to 10 (fast) and matters only for more than one frame.
pub struct Picture<'a> {
    pub pixels: &'a [u8],
    pub speed: u8,
}

impl Picture<'_> {
    fn animated(&self) -> bool {
        self.pixels.len() > FRAME_LEN
    }

    fn blob(&self) -> Result<Vec<u8>, Error> {
        let frames = self.pixels.len() / FRAME_LEN;
        if !self.pixels.len().is_multiple_of(FRAME_LEN) || !(1..=MAX_FRAMES).contains(&frames) {
            return Err(Error::BadPicture);
        }
        if !self.animated() {
            return Ok(self.pixels.to_vec());
        }
        let mut out = vec![0u8; 28];
        out[..4].copy_from_slice(b"\0DLX");
        out[4..6].copy_from_slice(&[0xFC, 0xFF]);
        out[8..11].copy_from_slice(&[0x60, 0x01, 0x03]);
        out[12] = frames as u8;
        out[15] = 1;
        out.extend([0xFF; 324]);
        let start = out.len() + 16;
        let offsets = start + 3 * 28;
        let data = offsets + frames * 4;
        for at in [start, offsets, data, data + self.pixels.len()] {
            out.extend((at as u32).to_le_bytes());
        }
        out.extend(record(&[21, 1, 0, 0, 0, 0, 0, 1]));
        out.extend(record(&[20, 3, 0, 1, 11 - self.speed.clamp(1, 10), 0, 0, frames as u8]));
        out.extend(record(&[20, 4]));
        out.extend((0..frames).flat_map(|i| ((i * FRAME_LEN) as u32).to_le_bytes()));
        out.extend_from_slice(self.pixels);
        out.extend([0xFC, 0xFF, 0, 0]);
        Ok(out)
    }
}

fn record(head: &[u8]) -> [u8; 28] {
    let mut r = [0; 28];
    r[..head.len()].copy_from_slice(head);
    r[10..12].copy_from_slice(&WIDTH.to_be_bytes());
    r[12..14].copy_from_slice(&HEIGHT.to_be_bytes());
    r
}

fn announce(len: u32, animated: bool) -> Vec<u8> {
    let size = len.to_be_bytes();
    let body = if animated {
        [&[4, 0, 8, 0, 0, 0xFF, 0xFC][..], &size, &[5, 0, 20], &[0xFF; 20]].concat()
    } else {
        [&[1, 0, 11, 0, 0, 0xFF, 0xFD][..], &size, &[0xFF; 3]].concat()
    };
    encode(0x0903, &body)
}

/// The blob cut into acknowledged blocks of checksummed packets. A header takes the first 25 bytes of block 0.
fn packets(blob: &[u8]) -> Vec<Vec<Vec<u8>>> {
    let mut header = vec![0x88, 0, 0];
    header.extend((blob.len() as u32 + 17).to_be_bytes());
    header.extend([0, 8, 5, 1, 0, 9]);
    header.extend([KEY, KEY].concat());
    header.extend([2, 2, 0xFF, 0xFF]);
    blob.chunks(BLOCK)
        .enumerate()
        .map(|(i, block)| {
            let bytes = if i == 0 { [&header, block].concat() } else { block.to_vec() };
            bytes.chunks(CHUNK).map(|c| [c, &[c.iter().fold(0, |a, b| a ^ b)]].concat()).collect()
        })
        .collect()
}

async fn expect(link: &mut impl Link, opcode: u16, step: &'static str, within: Duration) -> Result<Frame, Error> {
    for _ in 0..32 {
        match link.reply(within).await? {
            Some(f) if f.opcode == opcode => return Ok(f),
            Some(_) => {}
            None => break,
        }
    }
    Err(Error::Silent(step))
}

/// Shows a picture until another replaces it. About 50 seconds a frame.
pub async fn upload(link: &mut impl Link, picture: Picture<'_>, mut progress: impl FnMut(usize, usize)) -> Result<(), Error> {
    let blob = picture.blob()?;
    let first = |f: &Frame| f.body.first().copied().unwrap_or_default();

    link.command(&announce(blob.len() as u32, picture.animated())).await?;
    let code = first(&expect(link, 0x0904, "announce", REPLY).await?);
    if matches!(code, 1 | 5) {
        return Err(Error::Refused("announce", code));
    }
    link.command(&encode(0x0803, &[KEY, KEY].concat())).await?;
    let code = first(&expect(link, 0x0804, "begin", REPLY).await?);
    if code != 2 {
        return Err(Error::Refused("begin", code));
    }
    let mut armed = false;
    for _ in 0..20 {
        link.command(&encode(0x0013, &[0])).await?;
        armed = expect(link, 0x0014, "status", REPLY).await?.body.last() == Some(&3);
        if armed {
            break;
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    if !armed {
        return Err(Error::Silent("ready"));
    }

    let blocks = packets(&blob);
    let total = blocks.iter().map(Vec::len).sum();
    let mut sent = 0;
    let mut finished = false;
    for block in &blocks {
        for packet in block {
            link.bulk(packet).await?;
            sent += 1;
            progress(sent, total);
        }
        match first(&expect(link, 0x0806, "block", Duration::from_secs(8)).await?) {
            code @ (1 | 6) => return Err(Error::Refused("block", code)),
            code => finished = code == 2,
        }
    }
    if !finished {
        match first(&expect(link, 0x0806, "finish", Duration::from_secs(8)).await?) {
            2 => {}
            code => return Err(Error::Refused("finish", code)),
        }
    }
    Ok(())
}

/// Goes back to the picture the screen came with.
pub async fn restore(link: &mut impl Link) -> Result<(), Error> {
    link.command(&encode(0x0907, &[0, 0, 0xFF, 0xFE])).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// Answers as the documented screen does, and keeps what it was sent.
    #[derive(Default)]
    struct Fake {
        replies: VecDeque<Frame>,
        commands: Vec<u16>,
        received: Vec<u8>,
        pending: usize,
        expected: usize,
        refuse_block: bool,
    }

    impl Fake {
        fn say(&mut self, opcode: u16, code: u8) {
            self.replies.push_back(Frame { opcode, body: vec![code] });
        }
    }

    impl Link for Fake {
        async fn command(&mut self, data: &[u8]) -> Result<(), Error> {
            let f = crate::ble_frame::decode(data).unwrap();
            self.commands.push(f.opcode);
            match f.opcode {
                0x0903 => {
                    let at = 7;
                    self.expected = u32::from_be_bytes(f.body[at..at + 4].try_into().unwrap()) as usize + 25;
                    self.say(0x0702, 1);
                    self.say(0x0904, 4);
                }
                0x0803 => self.say(0x0804, 2),
                0x0013 => self.say(0x0014, 3),
                _ => {}
            }
            Ok(())
        }

        async fn bulk(&mut self, data: &[u8]) -> Result<(), Error> {
            let (sum, body) = data.split_last().unwrap();
            assert!(data.len() <= 244);
            assert_eq!(*sum, body.iter().fold(0, |a, b| a ^ b));
            self.received.extend(body);
            self.pending += body.len();
            let done = self.received.len() == self.expected;
            if self.received.len() == BLOCK + 25 || (self.received.len() > BLOCK + 25 && self.pending == BLOCK) || done {
                self.pending = 0;
                self.say(0x0806, if self.refuse_block { 6 } else { 5 });
                if done {
                    self.say(0x0806, 2);
                }
            }
            Ok(())
        }

        async fn reply(&mut self, _: Duration) -> Result<Option<Frame>, Error> {
            Ok(self.replies.pop_front())
        }
    }

    fn pixels(frames: usize) -> Vec<u8> {
        (0..frames * FRAME_LEN).map(|i| (i / 7) as u8).collect()
    }

    #[tokio::test]
    async fn the_screen_receives_every_pixel_of_a_still_picture() {
        let (p, mut s) = (pixels(1), Fake::default());
        let mut last = (0, 0);
        upload(&mut s, Picture { pixels: &p, speed: 5 }, |a, b| last = (a, b)).await.unwrap();
        assert_eq!(s.received[25..], p);
        assert_eq!(s.received[3..7], (p.len() as u32 + 17).to_be_bytes());
        assert_eq!(last.0, last.1);
        assert_eq!(s.commands, [0x0903, 0x0803, 0x0013]);
    }

    #[tokio::test]
    async fn an_animation_points_at_each_frame() {
        let (p, mut s) = (pixels(3), Fake::default());
        upload(&mut s, Picture { pixels: &p, speed: 5 }, |_, _| {}).await.unwrap();
        let blob = &s.received[25..];
        let word = |at: usize| u32::from_le_bytes(blob[at..at + 4].try_into().unwrap()) as usize;
        let (offsets, data) = (word(356), word(360));
        assert_eq!(word(352), 368);
        assert_eq!(blob[12], 3);
        for i in 0..3 {
            let at = data + word(offsets + i * 4);
            assert_eq!(blob[at..at + FRAME_LEN], p[i * FRAME_LEN..][..FRAME_LEN]);
        }
    }

    #[tokio::test]
    async fn a_refused_block_stops_the_upload() {
        let (p, mut s) = (pixels(1), Fake { refuse_block: true, ..Default::default() });
        assert_eq!(upload(&mut s, Picture { pixels: &p, speed: 5 }, |_, _| {}).await, Err(Error::Refused("block", 6)));
        assert!(s.received.len() < 2 * BLOCK);
    }

    #[tokio::test]
    async fn pictures_of_the_wrong_size_are_never_sent() {
        for len in [0, FRAME_LEN - 1, (MAX_FRAMES + 1) * FRAME_LEN] {
            let mut s = Fake::default();
            assert_eq!(upload(&mut s, Picture { pixels: &vec![0; len], speed: 5 }, |_, _| {}).await, Err(Error::BadPicture));
            assert_eq!(s.commands, []);
        }
    }
}
