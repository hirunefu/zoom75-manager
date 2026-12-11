//! Keeps the keyboard's screen up to date with this PC's values.
use crate::{
    device::Device,
    sensors::{Readings, Sensors},
};
use chrono::{Datelike, Timelike};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use zoom75::screen::{Clock, ScreenValue};

const TICK: Duration = Duration::from_secs(2);
const CLOCK_EVERY: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Off,
    CpuTemp,
    CpuLoad,
    MemLoad,
    GpuTemp,
    GpuLoad,
}

impl Source {
    fn value(self, r: &Readings) -> Option<u8> {
        match self {
            Self::Off => None,
            Self::CpuTemp => r.cpu_temp,
            Self::CpuLoad => r.cpu_load,
            Self::MemLoad => r.mem_load,
            Self::GpuTemp => r.gpu_temp,
            Self::GpuLoad => r.gpu_load,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct FeedConfig {
    pub enabled: bool,
    pub clock: bool,
    pub cpu: Source,
    pub gpu: Source,
    pub fan: bool,
    pub net: bool,
}

impl Default for FeedConfig {
    fn default() -> Self {
        Self { enabled: false, clock: true, cpu: Source::CpuLoad, gpu: Source::GpuTemp, fan: true, net: true }
    }
}

impl FeedConfig {
    fn values(&self, r: &Readings) -> Vec<ScreenValue> {
        [
            self.cpu.value(r).map(ScreenValue::CpuTemp),
            self.gpu.value(r).map(ScreenValue::GpuTemp),
            r.gpu_fan.filter(|_| self.fan).map(ScreenValue::FanRpm),
            r.net.filter(|_| self.net).map(ScreenValue::NetSpeed),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

pub struct Feed(Mutex<FeedConfig>);

impl Feed {
    pub fn new(config: FeedConfig) -> Self {
        Self(Mutex::new(config))
    }

    pub fn get(&self) -> FeedConfig {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set(&self, config: FeedConfig) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = config;
    }
}

pub fn spawn(app: AppHandle) {
    thread::spawn(move || {
        let mut sensors = Sensors::new();
        let mut clock_sent: Option<Instant> = None;
        loop {
            thread::sleep(TICK);
            let config = app.state::<Feed>().get();
            let watched = app.get_webview_window("main").is_some();
            if !config.enabled && !watched {
                continue;
            }
            let readings = sensors.sample();
            if config.enabled {
                let mut values = config.values(&readings);
                let clock_due = config.clock && clock_sent.is_none_or(|t| t.elapsed() > CLOCK_EVERY);
                if clock_due {
                    values.push(ScreenValue::Clock(now()));
                }
                let sent = app.state::<Device>().with(|port| values.iter().try_for_each(|v| port.send(&v.report())));
                match sent {
                    Ok(()) if clock_due => clock_sent = Some(Instant::now()),
                    Ok(()) => {}
                    // The keyboard came unplugged; set its clock again when it returns.
                    Err(_) => clock_sent = None,
                }
            }
            let _ = app.emit("readings", &readings);
        }
    });
}

fn now() -> Clock {
    let t = chrono::Local::now();
    Clock {
        year: t.year() as u16,
        month: t.month() as u8,
        day: t.day() as u8,
        hour: t.hour() as u8,
        minute: t.minute() as u8,
        second: t.second() as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sends_only_what_is_chosen_and_available() {
        let r = Readings { cpu_load: Some(12), gpu_temp: Some(40), gpu_fan: Some(900), ..Default::default() };
        let c = FeedConfig { cpu: Source::CpuTemp, fan: false, ..Default::default() };
        assert_eq!(c.values(&r), [ScreenValue::GpuTemp(40)]);
        let c = FeedConfig { gpu: Source::Off, ..Default::default() };
        assert_eq!(c.values(&r), [ScreenValue::CpuTemp(12), ScreenValue::FanRpm(900)]);
    }
}
