//! The one connection to the keyboard, opened when first needed and again after it drops.
use std::sync::{Mutex, PoisonError};
use zoom75::{
    sim::Sim,
    usb::{Channel, Error, Port},
};

pub struct Device {
    simulated: bool,
    port: Mutex<Option<Box<dyn Port>>>,
}

impl Device {
    pub fn new(simulated: bool) -> Self {
        Self { simulated, port: Mutex::new(None) }
    }

    pub fn with<T>(&self, f: impl FnOnce(&dyn Port) -> Result<T, Error>) -> Result<T, Error> {
        let mut slot = self.port.lock().unwrap_or_else(PoisonError::into_inner);
        let port = match slot.take() {
            Some(p) => p,
            None if self.simulated => Box::new(Sim::new()),
            None => Box::new(Channel::open()?),
        };
        let result = f(port.as_ref());
        if !matches!(result, Err(Error::Io(_) | Error::Timeout(_))) {
            *slot = Some(port);
        }
        result
    }
}

/// What the person sees when the keyboard cannot do something.
pub fn explain(e: Error) -> String {
    match e {
        Error::NotConnected => "ZOOM75がUSBで見つかりません。ケーブルをつないでください。".into(),
        Error::Io(_) | Error::Timeout(_) => "ZOOM75との通信が途切れました。ケーブルを確かめてください。".into(),
        Error::Unsupported(c) => format!("このキーボードでは使えない操作です（{c:#04x}）。"),
        Error::BadMacro(why) => format!("マクロを書き込めません。半角英数字だけを使い、全体を短くしてください。（{why}）"),
    }
}
