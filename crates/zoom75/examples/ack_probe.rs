//! Finds out what the status byte in the keyboard's reply to a screen report means.
use zoom75::{screen::*, usb::{Channel, Port}};

fn crc(r: &mut [u8; 32]) {
    r[6] = 0; r[7] = 0;
    let mut c = 0xFFFFu16;
    for b in *r { c ^= u16::from(b) << 8; for _ in 0..8 { c = if c & 0x8000 != 0 { (c << 1) ^ 0x1021 } else { c << 1 } } }
    r[6] = c as u8; r[7] = (c >> 8) as u8;
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ch = Channel::open()?;
    let cpu = ScreenValue::CpuTemp(51).report();
    let weather = ScreenValue::Weather { icon: WeatherIcon::PartlyCloudy, celsius: 17 }.report();
    let net = ScreenValue::NetSpeed(12300).report();
    let clock = ScreenValue::Clock(Clock { year: 2026, month: 12, day: 11, hour: 21, minute: 55, second: 0 }).report();
    let with = |r: &[u8; 32], f: &dyn Fn(&mut [u8; 32]), fix: bool| { let mut x = *r; f(&mut x); if fix { crc(&mut x) } x };
    let cases: Vec<(&str, [u8; 32])> = vec![
        ("cpu ok", cpu), ("weather ok", weather), ("cpu again", cpu), ("weather again", weather),
        ("cpu bad crc", with(&cpu, &|r| r[6] ^= 1, false)),
        ("weather bad crc", with(&weather, &|r| r[6] ^= 1, false)),
        ("cpu bad inner sum", with(&cpu, &|r| r[15] ^= 1, true)),
        ("weather sum FF", with(&weather, &|r| r[16] = 0xFF, true)),
        ("weather no outer change celsius 18", ScreenValue::Weather { icon: WeatherIcon::Sun, celsius: 18 }.report()),
        ("net", net), ("net outer 10", with(&net, &|r| r[5] = 10, true)),
        ("clock 0x3F", clock),
        ("clock 0x38 type 3", with(&clock, &|r| { r[9] = 0x38; r[1] = 3; let n = 22; r[n] = 0; let s = r[8..22].iter().fold(0u8, |a, b| a.wrapping_add(*b)); r[n] = !s % 255 }, true)),
    ];
    for (name, r) in cases {
        ch.send(&r)?;
        let mut st = vec![];
        while let Some(x) = ch.receive(300)? { st.push(x[..12].to_vec()) }
        println!("{name:36} crc={:02x}{:02x} -> {st:02x?}", r[7], r[6]);
    }
    Ok(())
}
