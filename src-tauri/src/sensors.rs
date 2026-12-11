//! Values this PC can show on the keyboard's screen.
use nvml_wrapper::{Nvml, enum_wrappers::device::TemperatureSensor};
use serde::Serialize;
use std::{
    io::{Read, Write},
    net::TcpStream,
    time::{Duration, Instant},
};
use sysinfo::{Networks, System};

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readings {
    pub cpu_temp: Option<u8>,
    pub cpu_load: Option<u8>,
    pub mem_load: Option<u8>,
    pub gpu_temp: Option<u8>,
    pub gpu_load: Option<u8>,
    pub gpu_fan: Option<u16>,
    /// In units of 0.01 Mbps, both directions.
    pub net: Option<u32>,
}

pub struct Sensors {
    system: Option<System>,
    networks: Option<Networks>,
    nvml: Option<Nvml>,
    sampled: Instant,
    next_cpu_temp_try: Instant,
}

impl Sensors {
    pub fn new() -> Self {
        Self {
            system: System::new().ok(),
            networks: Networks::new_with_refreshed_list().ok(),
            nvml: Nvml::init().ok(),
            sampled: Instant::now(),
            next_cpu_temp_try: Instant::now(),
        }
    }

    pub fn sample(&mut self) -> Readings {
        let cpu_temp = self.cpu_temp();
        let seconds = self.sampled.elapsed().as_secs_f64().max(0.1);
        self.sampled = Instant::now();
        let mut r = Readings { cpu_temp, ..Default::default() };
        if let Some(s) = &mut self.system {
            s.refresh_cpu_usage();
            s.refresh_memory();
            r.cpu_load = Some(s.global_cpu_usage().round() as u8);
            r.mem_load = (s.used_memory() * 100).checked_div(s.total_memory()).map(|v| v as u8);
        }
        if let Some(n) = &mut self.networks {
            n.refresh(true);
            let bytes: u64 = n.values().map(|n| n.received() + n.transmitted()).sum();
            r.net = Some((bytes as f64 * 8.0 / seconds / 10_000.0) as u32);
        }
        if let Some(gpu) = self.nvml.as_ref().and_then(|n| n.device_by_index(0).ok()) {
            r.gpu_temp = gpu.temperature(TemperatureSensor::Gpu).ok().map(|t| t as u8);
            r.gpu_load = gpu.utilization_rates().ok().map(|u| u.gpu as u8);
            r.gpu_fan = gpu.fan_speed_rpm(0).ok().map(|v| v as u16);
        }
        r
    }

    /// Windows gives CPU temperature only to administrators, so this asks LibreHardwareMonitor's local web server.
    fn cpu_temp(&mut self) -> Option<u8> {
        if Instant::now() < self.next_cpu_temp_try {
            return None;
        }
        let found = monitor_json().and_then(|v| cpu_temp_in(&v));
        if found.is_none() {
            self.next_cpu_temp_try = Instant::now() + Duration::from_secs(30);
        }
        found
    }
}

fn monitor_json() -> Option<serde_json::Value> {
    let mut s = TcpStream::connect_timeout(&([127, 0, 0, 1], 8085).into(), Duration::from_millis(300)).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(800))).ok()?;
    s.write_all(b"GET /data.json HTTP/1.0\r\nHost: localhost\r\n\r\n").ok()?;
    let mut body = Vec::new();
    s.read_to_end(&mut body).ok()?;
    let start = body.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    serde_json::from_slice(&body[start..]).ok()
}

fn cpu_temp_in(node: &serde_json::Value) -> Option<u8> {
    let text = |k: &str| node[k].as_str().unwrap_or_default();
    if text("SensorId").contains("cpu") && text("Type") == "Temperature" {
        let number: String = text("Value").chars().take_while(|c| c.is_ascii_digit()).collect();
        return number.parse().ok();
    }
    node["Children"].as_array()?.iter().find_map(cpu_temp_in)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_cpu_temperature_among_other_sensors() {
        let v = serde_json::json!({"Children": [
            {"SensorId": "/gpu-nvidia/0/temperature/0", "Type": "Temperature", "Value": "40.0 °C"},
            {"Children": [
                {"SensorId": "/amdcpu/0/load/0", "Type": "Load", "Value": "7.0 %"},
                {"SensorId": "/amdcpu/0/temperature/2", "Type": "Temperature", "Value": "51.6 °C"}]}]});
        assert_eq!(cpu_temp_in(&v), Some(51));
    }
}
