//! The keyboard's USB raw HID channel. One owner, because replies carry no request id.
use hidapi::{HidApi, HidDevice};

pub const VENDOR: u16 = 0x1EA7;
pub const PRODUCT: u16 = 0xCED3;
pub const PACKET: usize = 32;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("ZOOM75 is not connected over USB")]
    NotConnected,
    #[error("USB communication failed: {0}")]
    Io(#[from] hidapi::HidError),
    #[error("the keyboard did not answer command {0:#04x}")]
    Timeout(u8),
    #[error("the keyboard does not support command {0:#04x}")]
    Unsupported(u8),
    #[error("macros can hold only ASCII text and must fit in the keyboard: {0}")]
    BadMacro(String),
}

/// Something that exchanges 32-byte packets with a ZOOM75: the real keyboard or [`crate::sim::Sim`].
pub trait Port: Send {
    fn send(&self, packet: &[u8; PACKET]) -> Result<(), Error>;
    fn receive(&self, timeout_ms: i32) -> Result<Option<[u8; PACKET]>, Error>;

    /// Sends a VIA command and returns its reply. A reply echoes the command and its first `echo` arguments.
    fn request(&self, command: u8, args: &[u8], echo: usize) -> Result<[u8; PACKET], Error> {
        let mut packet = [0u8; PACKET];
        packet[0] = command;
        packet[1..=args.len()].copy_from_slice(args);
        while self.receive(0)?.is_some() {}
        self.send(&packet)?;
        for _ in 0..8 {
            let Some(reply) = self.receive(500)? else { break };
            if reply[1..=echo] != packet[1..=echo] {
                continue;
            }
            if reply[0] == command {
                return Ok(reply);
            }
            if reply[0] == 0xFF {
                return Err(Error::Unsupported(command));
            }
        }
        Err(Error::Timeout(command))
    }
}

pub struct Channel(HidDevice);

impl Channel {
    pub fn open() -> Result<Self, Error> {
        let api = HidApi::new()?;
        let info = api
            .device_list()
            .find(|d| (d.vendor_id(), d.product_id()) == (VENDOR, PRODUCT) && (d.usage_page(), d.usage()) == (0xFF60, 0x61))
            .ok_or(Error::NotConnected)?;
        Ok(Self(info.open_device(&api)?))
    }
}

impl Port for Channel {
    fn send(&self, packet: &[u8; PACKET]) -> Result<(), Error> {
        let mut out = [0u8; PACKET + 1];
        out[1..].copy_from_slice(packet);
        self.0.write(&out)?;
        Ok(())
    }

    fn receive(&self, timeout_ms: i32) -> Result<Option<[u8; PACKET]>, Error> {
        let mut buf = [0u8; PACKET];
        Ok((self.0.read_timeout(&mut buf, timeout_ms)? > 0).then_some(buf))
    }
}
