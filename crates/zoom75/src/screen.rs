//! Live values the screen module shows, sent as 32-byte USB raw HID reports.
//!
//! `1C 00 00 00 00 <outer len> <crc16 lo> <crc16 hi> A5 <field> <len u16be> <data> <sum>`

pub const REPORT_LEN: usize = 32;
const DATA_AT: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WeatherIcon {
    Sun = 1,
    Cloud = 2,
    PartlyCloudy = 3,
    Rain = 4,
    Snow = 5,
    Thunder = 6,
    Fog = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenValue {
    CpuTemp(u8),
    GpuTemp(u8),
    FanRpm(u16),
    /// In units of 0.01 Mbps.
    NetSpeed(u32),
    Weather { icon: WeatherIcon, celsius: u8 },
    Clock(Clock),
}

impl ScreenValue {
    pub fn report(self) -> [u8; REPORT_LEN] {
        match self {
            Self::CpuTemp(c) => build(0x37, 0x08, &[0, 0, c]),
            Self::GpuTemp(c) => build(0x38, 0x08, &[0, 0, c]),
            Self::FanRpm(rpm) => {
                let [hi, lo] = rpm.to_be_bytes();
                build(0x39, 0x08, &[0, hi, lo])
            }
            Self::NetSpeed(v) => {
                let [a, b, c, d] = v.to_be_bytes();
                build(0x3D, 0x08, &[0, a, b, c, d])
            }
            Self::Weather { icon, celsius } => build(0x3B, 0x09, &[0, icon as u8, 0, celsius]),
            Self::Clock(t) => {
                let [hi, lo] = t.year.to_be_bytes();
                build(0x3F, 0x0F, &[0, 1, hi, lo, t.month, t.day, t.hour, t.minute, t.second, 1])
            }
        }
    }
}

fn build(field: u8, outer_len: u8, data: &[u8]) -> [u8; REPORT_LEN] {
    let mut r = [0u8; REPORT_LEN];
    r[8] = 0xA5;
    r[9] = field;
    r[11] = data.len() as u8;
    r[DATA_AT..DATA_AT + data.len()].copy_from_slice(data);
    let sum = r.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    r[DATA_AT + data.len()] = !sum % 255;
    r[0] = 0x1C;
    r[5] = outer_len;
    let [hi, lo] = crc16(&r).to_be_bytes();
    r[6] = lo;
    r[7] = hi;
    r
}

/// CRC-16/CCITT-FALSE.
fn crc16(data: &[u8]) -> u16 {
    data.iter().fold(0xFFFF, |crc, b| {
        (0..8).fold(crc ^ (u16::from(*b) << 8), |c, _| if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_the_published_check_value() {
        assert_eq!(crc16(b"123456789"), 0x29B1);
    }

    #[test]
    fn cpu_temperature_lays_out_like_the_vendor_report() {
        let r = ScreenValue::CpuTemp(42).report();
        assert_eq!(r[0..6], [0x1C, 0, 0, 0, 0, 8]);
        assert_eq!(r[8..16], [0xA5, 0x37, 0, 3, 0, 0, 42, !(0xA5u8.wrapping_add(0x37 + 3 + 42)) % 255]);
        let mut blank = r;
        blank[6] = 0;
        blank[7] = 0;
        assert_eq!(u16::from_le_bytes([r[6], r[7]]), crc16(&blank));
    }
}
