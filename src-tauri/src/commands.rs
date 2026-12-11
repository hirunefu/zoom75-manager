//! What the web side can ask for.
use crate::{
    device::{Device, explain},
    feed::{Feed, FeedConfig},
    store::{ProfileEntry, Snapshot, Store},
};
use serde::Deserialize;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use zoom75::{
    macros::Macro,
    usb::{Error, Port},
    via::{self, COLS, Layer, ROWS, Rgb},
};

type Reply<T> = Result<T, String>;

/// QK_BOOT. Pressing it drops the keyboard into its firmware loader, so the app never assigns it.
const BOOTLOADER: u16 = 0x7C00;

#[derive(Debug, Deserialize)]
pub struct KeyChange {
    layer: u8,
    row: u8,
    col: u8,
    code: u16,
}

fn disk(e: impl std::fmt::Display) -> String {
    format!("ファイルを読み書きできません。（{e}）")
}

fn read(port: &dyn Port) -> Result<Snapshot, Error> {
    Ok(Snapshot { layers: via::read_keymap(port)?, rgb: via::read_rgb(port)?, macros: via::read_macros(port)? })
}

#[tauri::command(async)]
pub fn ping(device: State<Device>) -> bool {
    device.with(via::protocol_version).is_ok()
}

#[tauri::command(async)]
pub fn snapshot(device: State<Device>) -> Reply<Snapshot> {
    device.with(read).map_err(explain)
}

#[tauri::command(async)]
pub fn write_keys(device: State<Device>, store: State<Store>, changes: Vec<KeyChange>) -> Reply<Vec<Layer>> {
    let before = device.with(read).map_err(explain)?;
    let fits = |c: &KeyChange| (c.layer as usize) < before.layers.len() && (c.row as usize) < ROWS && (c.col as usize) < COLS;
    let current = |c: &KeyChange| before.layers[c.layer as usize][c.row as usize][c.col as usize];
    if let Some(bad) = changes.iter().find(|c| !fits(c) || (c.code == BOOTLOADER && current(c) != BOOTLOADER)) {
        return Err(format!("割り当てられないキーが含まれています。（{bad:?}）"));
    }
    store.backup(before).map_err(disk)?;
    let after = device
        .with(|port| {
            for c in &changes {
                via::write_key(port, c.layer, c.row, c.col, c.code)?;
            }
            via::read_keymap(port)
        })
        .map_err(explain)?;
    match changes.iter().filter(|c| after[c.layer as usize][c.row as usize][c.col as usize] != c.code).count() {
        0 => Ok(after),
        n => Err(format!("{n}個のキーが書き込まれませんでした。")),
    }
}

#[tauri::command(async)]
pub fn write_rgb(device: State<Device>, rgb: Rgb) -> Reply<()> {
    device.with(|port| via::write_rgb(port, rgb)).map_err(explain)
}

#[tauri::command(async)]
pub fn save_rgb(device: State<Device>) -> Reply<()> {
    device.with(via::save_rgb).map_err(explain)
}

#[tauri::command(async)]
pub fn write_macros(device: State<Device>, store: State<Store>, macros: Vec<Macro>) -> Reply<Vec<Macro>> {
    let before = device.with(read).map_err(explain)?;
    store.backup(before).map_err(disk)?;
    device
        .with(|port| {
            via::write_macros(port, &macros)?;
            via::read_macros(port)
        })
        .map_err(explain)
}

#[tauri::command(async)]
pub fn profiles(store: State<Store>) -> Reply<Vec<ProfileEntry>> {
    store.list().map_err(disk)
}

#[tauri::command(async)]
pub fn profile_save(device: State<Device>, store: State<Store>, name: String) -> Reply<()> {
    let snapshot = device.with(read).map_err(explain)?;
    store.save_profile(name, snapshot).map_err(disk)
}

#[tauri::command(async)]
pub fn profile_load(store: State<Store>, id: String, backup: bool) -> Reply<Snapshot> {
    store.load(&id, backup).map_err(disk)
}

#[tauri::command(async)]
pub fn profile_delete(store: State<Store>, id: String, backup: bool) -> Reply<()> {
    store.delete(&id, backup).map_err(disk)
}

#[tauri::command(async)]
pub fn open_data_folder(store: State<Store>) -> Reply<()> {
    std::process::Command::new("explorer").arg(store.dir()).spawn().map(drop).map_err(disk)
}

#[tauri::command]
pub fn feed(feed: State<Feed>) -> FeedConfig {
    feed.get()
}

#[tauri::command(async)]
pub fn set_feed(feed: State<Feed>, store: State<Store>, config: FeedConfig) -> Reply<()> {
    feed.set(config);
    store.update(|s| s.feed = config).map_err(disk)
}

#[tauri::command]
pub fn ui_prefs(store: State<Store>) -> serde_json::Value {
    store.settings().ui
}

#[tauri::command(async)]
pub fn set_ui_prefs(store: State<Store>, prefs: serde_json::Value) -> Reply<()> {
    store.update(|s| s.ui = prefs).map_err(disk)
}

#[tauri::command(async)]
pub fn autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command(async)]
pub fn set_autostart(app: AppHandle, on: bool) -> Reply<()> {
    let launch = app.autolaunch();
    if on { launch.enable() } else { launch.disable() }.map_err(|e| format!("自動起動を変えられません。（{e}）"))
}
