//! Reads the keyboard, then shows test values on the screen. Writes no stored setting.
use std::{thread::sleep, time::Duration};
use zoom75::{screen::*, usb::{Channel, Port}, via};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ch = Channel::open()?;
    println!("protocol {} rgb {:?}", via::protocol_version(&ch)?, via::read_rgb(&ch)?);
    let layers = via::read_keymap(&ch)?;
    println!("layers {} first row {:04x?}", layers.len(), layers[0][0]);
    let n: Vec<u8> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    if let [yy, month, day, hour, minute, second] = n[..] {
        let clock = Clock { year: 2000 + u16::from(yy), month, day, hour, minute, second };
        for v in [
            ScreenValue::Clock(clock),
            ScreenValue::CpuTemp(51),
            ScreenValue::GpuTemp(62),
            ScreenValue::FanRpm(1234),
            ScreenValue::NetSpeed(12300),
            ScreenValue::Weather { icon: WeatherIcon::PartlyCloudy, celsius: 17 },
        ] {
            ch.send(&v.report())?;
            let mut replies = vec![];
            while let Some(r) = ch.receive(300)? { replies.push(r) }
            println!("{v:?} -> {replies:02x?}");
            sleep(Duration::from_millis(200));
        }
    }
    Ok(())
}
