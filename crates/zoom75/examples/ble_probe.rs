//! Read-only probe of the screen module over Bluetooth. Sends queries only.
use btleplug::{api::{Central, Manager as _, Peripheral as _, ScanFilter, WriteType, CharPropFlags}, platform::Manager};
use futures::StreamExt;
use std::time::Duration;
use uuid::{Uuid, uuid};
const SERVICE: Uuid = uuid!("1f40eaf8-aab4-14a3-f1ba-f61f35cddbaa");
const WRITE: Uuid = uuid!("1f400001-aab4-14a3-f1ba-f61f35cddbaa");
const NOTIFY: Uuid = uuid!("1f400002-aab4-14a3-f1ba-f61f35cddbaa");
const BATTERY: Uuid = uuid!("00002a19-0000-1000-8000-00805f9b34fb");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let adapter = Manager::new().await?.adapters().await?.into_iter().next().ok_or("no adapter")?;
    adapter.start_scan(ScanFilter::default()).await?;
    let mut screen = None;
    let mut seen = 0;
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let all = adapter.peripherals().await?;
        seen = all.len();
        for p in all {
            if let Some(pr) = p.properties().await? {
                let name = pr.local_name.unwrap_or_default();
                if pr.services.contains(&SERVICE) || name.to_lowercase().contains("zoom") {
                    println!("found {name:?} rssi={:?} services={:?}", pr.rssi, pr.services);
                    screen = Some(p);
                }
            }
        }
        if screen.is_some() { break }
    }
    adapter.stop_scan().await?;
    let Some(p) = screen else { println!("screen not found ({seen} other BLE devices seen)"); return Ok(()) };
    p.connect().await?;
    p.discover_services().await?;
    let chars = p.characteristics();
    for c in &chars { println!("char {} {:?}", c.uuid, c.properties) }
    if let Some(b) = chars.iter().find(|c| c.uuid == BATTERY) { println!("battery {:?}", p.read(b).await) }
    let w = chars.iter().find(|c| c.uuid == WRITE).ok_or("no write char")?;
    let n = chars.iter().find(|c| c.uuid == NOTIFY && c.properties.contains(CharPropFlags::NOTIFY)).ok_or("no notify")?;
    p.subscribe(n).await?;
    let mut ev = p.notifications().await?;
    tokio::time::sleep(Duration::from_millis(500)).await;
    for (name, msg) in [("clock1", vec![0x54, 0x0a]), ("version", zoom75::ble_frame::encode(1, &[])), ("status", zoom75::ble_frame::encode(0x13, &[0])), ("clock", vec![0x54, 0x0a])] {
        p.write(w, &msg, WriteType::WithResponse).await?;
        while let Ok(Some(d)) = tokio::time::timeout(Duration::from_millis(1500), ev.next()).await {
            println!("{name}: {:02x?}", d.value);
        }
    }
    p.disconnect().await?;
    Ok(())
}
