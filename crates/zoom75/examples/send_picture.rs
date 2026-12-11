//! Sends a raw RGB565 frame file to the screen: `cargo run --example send_picture -- file.rgb`.
use zoom75::{ble::Screen, dial};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pixels = std::fs::read(std::env::args().nth(1).ok_or("give a file")?)?;
    let mut screen = Screen::connect().await?;
    let start = std::time::Instant::now();
    let mut shown = 0;
    let sent = dial::upload(&mut screen, dial::Picture { pixels: &pixels, speed: 5 }, |a, b| {
        if a * 10 / b != shown {
            shown = a * 10 / b;
            println!("{}% {:?}", shown * 10, start.elapsed());
        }
    })
    .await;
    screen.close().await;
    println!("{sent:?} in {:?}", start.elapsed());
    Ok(())
}
