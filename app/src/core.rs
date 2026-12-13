//! What the windows can ask for. Everything here may block, so call it from the background.
use crate::{
    device::{Device, explain, explain_screen},
    feed::{Feed, FeedConfig},
    keycodes::IME_TOGGLE,
    sensors::Readings,
    store::{ProfileEntry, Snapshot, Store},
    system::ime_key,
};
use futures::channel::mpsc::UnboundedSender;
use std::{
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::Duration,
};
use zoom75::{
    ble::Screen,
    dial::{self, Picture},
    macros::Macro,
    usb::{Error, Port},
    via::{self, COLS, Layer, ROWS, Rgb},
};

pub type Reply<T> = Result<T, String>;

/// QK_BOOT. Pressing it drops the keyboard into its firmware loader, so the app never assigns it.
pub const BOOTLOADER: u16 = 0x7C00;
const SENDING: &str = "いま別の画像を送っています。";

#[derive(Debug, Clone, Copy)]
pub struct KeyChange {
    pub layer: u8,
    pub row: u8,
    pub col: u8,
    pub code: u16,
}

pub struct Core {
    pub device: Device,
    pub store: Store,
    pub feed: Feed,
    /// The open window, if any, that shows this PC's values.
    pub watcher: Mutex<Option<UnboundedSender<Readings>>>,
    /// One transfer at a time: the screen takes a single Bluetooth connection.
    transfer: Mutex<()>,
}

fn disk(e: impl std::fmt::Display) -> String {
    format!("ファイルを読み書きできません。（{e}）")
}

fn read(port: &dyn Port) -> Result<Snapshot, Error> {
    Ok(Snapshot { layers: via::read_keymap(port)?, rgb: via::read_rgb(port)?, macros: via::read_macros(port)? })
}

impl Core {
    pub fn open(dir: PathBuf, simulated: bool) -> std::io::Result<Self> {
        let store = Store::open(dir)?;
        ime_key(store.settings().ime_key);
        Ok(Self {
            device: Device::new(simulated),
            feed: Feed::new(store.settings().feed),
            store,
            watcher: Mutex::new(None),
            transfer: Mutex::new(()),
        })
    }

    pub fn ping(&self) -> bool {
        self.device.with(via::protocol_version).is_ok()
    }

    pub fn snapshot(&self) -> Reply<Snapshot> {
        let got = self.device.with(read).map_err(explain)?;
        self.look_for_ime_key(&got.layers);
        Ok(got)
    }

    /// The app takes F24 from other programs only while the keyboard has a key for it.
    fn look_for_ime_key(&self, layers: &[Layer]) {
        let on = layers.iter().flatten().flatten().any(|code| *code == IME_TOGGLE);
        ime_key(on);
        if self.store.settings().ime_key != on && let Err(e) = self.store.update(|s| s.ime_key = on) {
            eprintln!("settings: {e}");
        }
    }

    pub fn write_keys(&self, changes: &[KeyChange]) -> Reply<Vec<Layer>> {
        let before = self.device.with(read).map_err(explain)?;
        let fits = |c: &KeyChange| (c.layer as usize) < before.layers.len() && (c.row as usize) < ROWS && (c.col as usize) < COLS;
        let current = |c: &KeyChange| before.layers[c.layer as usize][c.row as usize][c.col as usize];
        if let Some(bad) = changes.iter().find(|c| !fits(c) || (c.code == BOOTLOADER && current(c) != BOOTLOADER)) {
            return Err(format!("割り当てられないキーが含まれています。（{bad:?}）"));
        }
        self.store.backup(before).map_err(disk)?;
        let after = self
            .device
            .with(|port| {
                for c in changes {
                    via::write_key(port, c.layer, c.row, c.col, c.code)?;
                }
                via::read_keymap(port)
            })
            .map_err(explain)?;
        self.look_for_ime_key(&after);
        match changes.iter().filter(|c| after[c.layer as usize][c.row as usize][c.col as usize] != c.code).count() {
            0 => Ok(after),
            n => Err(format!("{n}個のキーが書き込まれませんでした。")),
        }
    }

    pub fn write_rgb(&self, rgb: Rgb) -> Reply<()> {
        self.device.with(|port| via::write_rgb(port, rgb)).map_err(explain)
    }

    pub fn save_rgb(&self) -> Reply<()> {
        self.device.with(via::save_rgb).map_err(explain)
    }

    pub fn write_macros(&self, macros: &[Macro]) -> Reply<Vec<Macro>> {
        let before = self.device.with(read).map_err(explain)?;
        self.store.backup(before).map_err(disk)?;
        self.device
            .with(|port| {
                via::write_macros(port, macros)?;
                via::read_macros(port)
            })
            .map_err(explain)
    }

    pub fn profiles(&self) -> Reply<Vec<ProfileEntry>> {
        self.store.list().map_err(disk)
    }

    pub fn profile_save(&self, name: String) -> Reply<()> {
        let snapshot = self.device.with(read).map_err(explain)?;
        self.store.save_profile(name, snapshot).map_err(disk)
    }

    pub fn profile_load(&self, id: &str, backup: bool) -> Reply<Snapshot> {
        self.store.load(id, backup).map_err(disk)
    }

    pub fn profile_delete(&self, id: &str, backup: bool) -> Reply<()> {
        self.store.delete(id, backup).map_err(disk)
    }

    pub fn set_feed(&self, config: FeedConfig) -> Reply<()> {
        self.feed.set(config);
        self.store.update(|s| s.feed = config).map_err(disk)
    }

    pub fn open_data_folder(&self) -> Reply<()> {
        std::process::Command::new("explorer").arg(self.store.dir()).spawn().map(drop).map_err(disk)
    }

    /// `pixels` is RGB565 frames, `speed` how fast they play. `progress` runs from 0 to 1.
    pub fn send_picture(&self, pixels: &[u8], speed: u8, progress: impl Fn(f32)) -> Reply<()> {
        let _one = self.transfer.try_lock().map_err(|_| SENDING)?;
        if self.device.simulated() {
            for i in 1..=40 {
                std::thread::sleep(Duration::from_millis(50));
                progress(i as f32 / 40.);
            }
            return Ok(());
        }
        bluetooth(async |screen| dial::upload(screen, Picture { pixels, speed }, |sent, total| progress(sent as f32 / total as f32)).await)
    }

    pub fn restore_picture(&self) -> Reply<()> {
        let _one = self.transfer.try_lock().map_err(|_| SENDING)?;
        if self.device.simulated() {
            return Ok(());
        }
        bluetooth(async |screen| dial::restore(screen).await)
    }

    pub fn watched(&self) -> bool {
        self.watcher.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    pub fn show_readings(&self, readings: &Readings) {
        let mut watcher = self.watcher.lock().unwrap_or_else(PoisonError::into_inner);
        if watcher.as_ref().is_some_and(|w| w.unbounded_send(readings.clone()).is_err()) {
            *watcher = None;
        }
    }
}

fn bluetooth(work: impl AsyncFnOnce(&mut Screen) -> Result<(), dial::Error>) -> Reply<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    runtime.block_on(async {
        let mut screen = Screen::connect().await.map_err(explain_screen)?;
        let done = work(&mut screen).await;
        screen.close().await;
        done.map_err(explain_screen)
    })
}
