//! Files under the app data folder: settings, profiles, and a backup made before every write to the keyboard.
use crate::feed::FeedConfig;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};
use zoom75::{macros::Macro, via::{Layer, Rgb}};

const BACKUPS_KEPT: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub layers: Vec<Layer>,
    pub rgb: Rgb,
    pub macros: Vec<Macro>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedProfile {
    name: String,
    snapshot: Snapshot,
}

#[derive(Debug, Clone)]
pub struct ProfileEntry {
    pub id: String,
    pub name: String,
    pub saved_at: String,
    pub backup: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub feed: FeedConfig,
    /// What [`crate::theme::Theme::saved`] gives.
    pub ui: serde_json::Value,
    /// Key edits not yet written to the keyboard: layer, row, column, keycode.
    pub draft: Vec<(u8, u8, u8, u16)>,
    /// Whether the keyboard had a key for switching the input method when last read.
    pub ime_key: bool,
}

pub struct Store {
    dir: PathBuf,
    settings: Mutex<Settings>,
}

impl Store {
    pub fn open(dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(dir.join("profiles"))?;
        fs::create_dir_all(dir.join("backups"))?;
        let file = dir.join("settings.json");
        let settings = match read(&file) {
            Ok(s) => s,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Settings::default(),
            Err(_) => {
                fs::rename(&file, dir.join("settings.broken.json"))?;
                Settings::default()
            }
        };
        Ok(Self { dir, settings: Mutex::new(settings) })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> io::Result<()> {
        let mut s = self.settings.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut s);
        write(&self.dir.join("settings.json"), &*s)
    }

    pub fn save_profile(&self, name: String, snapshot: Snapshot) -> io::Result<()> {
        write(&self.file("profiles", &stamp())?, &SavedProfile { name, snapshot })
    }

    pub fn backup(&self, snapshot: Snapshot) -> io::Result<()> {
        write(&self.file("backups", &stamp())?, &SavedProfile { name: "自動バックアップ".into(), snapshot })?;
        let mut ids = self.ids("backups")?;
        ids.sort();
        for id in ids.iter().rev().skip(BACKUPS_KEPT) {
            fs::remove_file(self.file("backups", id)?)?;
        }
        Ok(())
    }

    pub fn list(&self) -> io::Result<Vec<ProfileEntry>> {
        let mut out = vec![];
        for folder in ["profiles", "backups"] {
            for id in self.ids(folder)? {
                let Ok(p) = read::<SavedProfile>(&self.file(folder, &id)?) else { continue };
                let saved_at = chrono::NaiveDateTime::parse_from_str(&id, STAMP).map(|t| t.format("%Y/%m/%d %H:%M:%S").to_string());
                out.push(ProfileEntry { saved_at: saved_at.unwrap_or_else(|_| id.clone()), id, name: p.name, backup: folder == "backups" });
            }
        }
        out.sort_by(|a, b| b.id.cmp(&a.id));
        Ok(out)
    }

    pub fn load(&self, id: &str, backup: bool) -> io::Result<Snapshot> {
        Ok(read::<SavedProfile>(&self.file(folder(backup), id)?)?.snapshot)
    }

    pub fn delete(&self, id: &str, backup: bool) -> io::Result<()> {
        fs::remove_file(self.file(folder(backup), id)?)
    }

    fn file(&self, folder: &str, id: &str) -> io::Result<PathBuf> {
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "bad profile id"));
        }
        Ok(self.dir.join(folder).join(format!("{id}.json")))
    }

    fn ids(&self, folder: &str) -> io::Result<Vec<String>> {
        let mut out = vec![];
        for entry in fs::read_dir(self.dir.join(folder))? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "json") {
                out.extend(path.file_stem().map(|s| s.to_string_lossy().into_owned()));
            }
        }
        Ok(out)
    }
}

const STAMP: &str = "%Y%m%d-%H%M%S-%3f";

fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S-%3f").to_string()
}

fn folder(backup: bool) -> &'static str {
    if backup { "backups" } else { "profiles" }
}

fn read<T: DeserializeOwned>(path: &Path) -> io::Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

/// Replaces the file in one step, so a crash leaves the old or the new content.
fn write<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zoom75::{sim::Sim, via};

    #[test]
    fn a_saved_profile_loads_back_and_ids_cannot_leave_the_folder() {
        let dir = std::env::temp_dir().join(format!("zoom75-store-{}", std::process::id()));
        let store = Store::open(dir.clone()).unwrap();
        let sim = Sim::new();
        let snap = Snapshot { layers: via::read_keymap(&sim).unwrap(), rgb: via::read_rgb(&sim).unwrap(), macros: via::read_macros(&sim).unwrap() };
        store.save_profile("仕事用".into(), snap.clone()).unwrap();
        let list = store.list().unwrap();
        assert_eq!(list[0].name, "仕事用");
        assert!(list[0].saved_at.contains('/'));
        assert_eq!(store.load(&list[0].id, false).unwrap().layers, snap.layers);
        assert!(store.load("../settings", false).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
