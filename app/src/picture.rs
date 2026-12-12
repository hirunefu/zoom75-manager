//! Turns picture files into what the keyboard's screen shows.
use image::{AnimationDecoder, DynamicImage, ImageFormat, ImageReader, RgbImage, RgbaImage, codecs::gif::GifDecoder, codecs::webp::WebPDecoder, imageops::FilterType};
use std::{io::BufReader, path::Path};
use zoom75::dial::{FRAME_LEN, HEIGHT, MAX_FRAMES, WIDTH};

pub const W: f32 = WIDTH as f32;
pub const H: f32 = HEIGHT as f32;

/// `x` and `y` shift the crop from the center, in screen pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Framing {
    pub zoom: f32,
    pub x: f32,
    pub y: f32,
}

impl Default for Framing {
    fn default() -> Self {
        Self { zoom: 1., x: 0., y: 0. }
    }
}

/// Larger pictures are shrunk on opening: the screen at the highest zoom needs no more than this.
const KEPT: f32 = 4.;

/// Reads a file's frames, thinning animations evenly to what the screen can hold.
pub fn decode(path: &Path) -> anyhow::Result<Vec<RgbaImage>> {
    let open = || anyhow::Ok(ImageReader::open(path)?.with_guessed_format()?);
    let moving = match open()?.format() {
        Some(ImageFormat::Gif) => thin(|| Ok(GifDecoder::new(BufReader::new(std::fs::File::open(path)?))?.into_frames()))?,
        Some(ImageFormat::WebP) if WebPDecoder::new(BufReader::new(std::fs::File::open(path)?))?.has_animation() => {
            thin(|| Ok(WebPDecoder::new(BufReader::new(std::fs::File::open(path)?))?.into_frames()))?
        }
        _ => vec![],
    };
    if !moving.is_empty() {
        return Ok(moving);
    }
    let mut decoder = open()?.into_decoder()?;
    let turn = image::ImageDecoder::orientation(&mut decoder)?;
    let mut picture = DynamicImage::from_decoder(decoder)?;
    picture.apply_orientation(turn);
    Ok(vec![shrink(picture.into_rgba8())])
}

/// Goes through the file twice, so that only the kept frames are ever in memory together.
fn thin(frames: impl Fn() -> anyhow::Result<image::Frames<'static>>) -> anyhow::Result<Vec<RgbaImage>> {
    let count = frames()?.take_while(Result::is_ok).count();
    let take = count.min(MAX_FRAMES);
    let wanted: Vec<usize> = (0..take).map(|i| i * count / take).collect();
    Ok(frames()?.enumerate().take(count).filter(|(i, _)| wanted.contains(i)).filter_map(|(_, f)| Some(shrink(f.ok()?.into_buffer()))).collect())
}

fn shrink(picture: RgbaImage) -> RgbaImage {
    let s = fit(&picture) * KEPT;
    if s >= 1. {
        return picture;
    }
    let side = |v: u32| ((v as f32 * s).round() as u32).max(1);
    image::imageops::resize(&picture, side(picture.width()), side(picture.height()), FilterType::Triangle)
}

/// The scale at which the picture just covers the screen.
pub fn fit(p: &RgbaImage) -> f32 {
    (W / p.width() as f32).max(H / p.height() as f32)
}

impl Framing {
    /// The same framing without an edge showing.
    pub fn within(self, p: &RgbaImage) -> Self {
        let s = fit(p) * self.zoom;
        let reach = |side: u32, screen: f32| ((side as f32 * s - screen) / 2.).max(0.);
        let (x, y) = (reach(p.width(), W), reach(p.height(), H));
        Self { x: self.x.clamp(-x, x), y: self.y.clamp(-y, y), ..self }
    }
}

/// What the screen will show, over black.
pub fn draw(p: &RgbaImage, f: Framing) -> RgbImage {
    let s = fit(p) * f.zoom;
    let (w, h) = (W / s, H / s);
    let left = ((p.width() as f32 - w) / 2. - f.x / s).clamp(0., (p.width() as f32 - w).max(0.));
    let top = ((p.height() as f32 - h) / 2. - f.y / s).clamp(0., (p.height() as f32 - h).max(0.));
    let mut black = p.clone();
    for px in black.pixels_mut() {
        let a = px[3] as u32;
        px.0 = [(px[0] as u32 * a / 255) as u8, (px[1] as u32 * a / 255) as u8, (px[2] as u32 * a / 255) as u8, 255];
    }
    // Averages the source area under each screen pixel, or blends neighbours when enlarging.
    RgbImage::from_fn(WIDTH as u32, HEIGHT as u32, |x, y| {
        let (x0, y0) = (left + x as f32 / s, top + y as f32 / s);
        sample(&black, x0, y0, 1. / s)
    })
}

fn sample(p: &RgbaImage, x: f32, y: f32, size: f32) -> image::Rgb<u8> {
    // At least one source pixel wide, centered on the area.
    let reach = size.max(1.) / 2.;
    let (cx, cy) = (x + size / 2., y + size / 2.);
    let (x0, x1, y0, y1) = (cx - reach, cx + reach, cy - reach, cy + reach);
    let mut sum = [0f32; 3];
    let mut total = 0.;
    for v in y0.floor() as i32..y1.ceil() as i32 {
        let h = (y1.min(v as f32 + 1.) - y0.max(v as f32)).max(0.);
        for u in x0.floor() as i32..x1.ceil() as i32 {
            let w = h * (x1.min(u as f32 + 1.) - x0.max(u as f32)).max(0.);
            let px = p.get_pixel(u.clamp(0, p.width() as i32 - 1) as u32, v.clamp(0, p.height() as i32 - 1) as u32);
            for (s, c) in sum.iter_mut().zip(px.0) {
                *s += w * c as f32;
            }
            total += w;
        }
    }
    image::Rgb(sum.map(|v| (v / total).round() as u8))
}

/// RGB565, big-endian, all frames in a row.
pub fn pixels(frames: &[RgbaImage], f: Framing) -> Vec<u8> {
    let mut out = Vec::with_capacity(frames.len() * FRAME_LEN);
    for p in frames {
        for px in draw(p, f).pixels() {
            let [r, g, b] = px.0.map(u16::from);
            out.extend(((r >> 3) << 11 | (g >> 2) << 5 | b >> 3).to_be_bytes());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Delay, Frame, Rgba, codecs::gif::GifEncoder};

    #[test]
    fn framing_moves_the_picture_and_stops_at_its_edge() {
        // Twice as wide as the screen's shape: left half red, right half blue.
        let p = RgbaImage::from_fn(1280, 344, |x, _| if x < 640 { Rgba([255, 0, 0, 255]) } else { Rgba([0, 0, 255, 255]) });
        let center = draw(&p, Framing::default());
        assert_eq!((center.get_pixel(0, 80).0, center.get_pixel(319, 80).0), ([255, 0, 0], [0, 0, 255]));
        let right = Framing { x: 9999., ..Default::default() }.within(&p);
        assert_eq!(right.x, 160.);
        assert_eq!(draw(&p, right).get_pixel(319, 80).0, [255, 0, 0]);
    }

    #[test]
    fn pixels_are_big_endian_565_over_black() {
        let p = RgbaImage::from_pixel(320, 172, Rgba([255, 255, 255, 0]));
        assert!(pixels(&[p], Framing::default()).iter().all(|b| *b == 0));
        let p = RgbaImage::from_pixel(320, 172, Rgba([255, 0, 0, 255]));
        let out = pixels(&[p], Framing::default());
        assert_eq!((out.len(), &out[..2]), (FRAME_LEN, &[0xF8, 0][..]));
    }

    #[test]
    fn long_animations_are_thinned_evenly() {
        let path = std::env::temp_dir().join(format!("zoom75-{}.gif", std::process::id()));
        let frames = (0..30u8).map(|i| Frame::from_parts(RgbaImage::from_pixel(8, 8, Rgba([i * 8, 0, 0, 255])), 0, 0, Delay::from_numer_denom_ms(50, 1)));
        GifEncoder::new(std::fs::File::create(&path).unwrap()).encode_frames(frames).unwrap();
        let got = decode(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(got.len(), MAX_FRAMES);
        assert!(got[0].get_pixel(0, 0)[0] < got[8].get_pixel(0, 0)[0]);
    }
}
