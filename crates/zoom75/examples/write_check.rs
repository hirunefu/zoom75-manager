//! Changes the A key and the lighting on a real keyboard, then puts both back: `-- backup.json`.
use std::{thread::sleep, time::Duration};
use zoom75::{usb::Channel, via};

const A: (u8, u8, u8) = (0, 3, 1);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("give a backup file")?;
    let ch = Channel::open()?;
    let (keys, rgb, macros) = (via::read_keymap(&ch)?, via::read_rgb(&ch)?, via::read_macros(&ch)?);
    let backup = serde_json::json!({ "layers": keys, "rgb": rgb, "macros": macros });
    let mut file = std::fs::File::create_new(&path)?;
    std::io::Write::write_all(&mut file, serde_json::to_string_pretty(&backup)?.as_bytes())?;
    file.sync_all()?;
    println!("backup saved, lighting {rgb:?}");

    let (l, r, c) = A;
    let was = keys[l as usize][r as usize][c as usize];
    if was != 0x04 {
        return Err(format!("expected A, found {was:#06x}; nothing written").into());
    }
    let changed = via::write_key(&ch, l, r, c, 0x05).and_then(|()| via::read_keymap(&ch));
    for _ in 0..3 {
        if via::write_key(&ch, l, r, c, was).is_ok() {
            break;
        }
    }
    let mut expected = keys.clone();
    expected[l as usize][r as usize][c as usize] = 0x05;
    println!("A became B, nothing else moved: {}", changed? == expected);

    let test = via::Rgb { brightness: 200, effect: 1, speed: 128, hue: 0, saturation: 255 };
    let lit = via::write_rgb(&ch, test).and_then(|()| via::read_rgb(&ch));
    sleep(Duration::from_secs(4));
    for _ in 0..3 {
        if via::write_rgb(&ch, rgb).is_ok() {
            break;
        }
    }
    println!("lighting changed: {:?}", lit? == test);
    println!("keys restored: {}, lighting restored: {}, macros untouched: {}", via::read_keymap(&ch)? == keys, via::read_rgb(&ch)? == rgb, via::read_macros(&ch)? == macros);
    Ok(())
}
