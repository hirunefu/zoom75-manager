//! Putting a picture on the keyboard's screen.
use super::{
    look::look,
    widgets::{button, clickable, drag_area, heading, note, row, slider, stack},
};
use crate::{
    keyboard::Keyboard,
    picture::{Framing, H, W, decode, draw, pixels},
};
use futures::StreamExt;
use gpui::{
    BoxShadow, Context, CursorStyle, Entity, ExternalPaths, PathPromptOptions, RenderImage, SharedString, Subscription, Task, Window, black, div, img, prelude::*, px, relative, rgb,
    white,
};
use image::{DynamicImage, Frame, RgbaImage};
use std::{path::PathBuf, sync::Arc, time::Duration};
use zoom75::dial::MAX_FRAMES;

const DEFAULT_SPEED: f64 = 5.;
/// The real screen's corners, 18 of its pixels.
const CORNER: f32 = 18.;

pub struct Picture {
    kb: Entity<Keyboard>,
    frames: Arc<Vec<RgbaImage>>,
    name: SharedString,
    framing: Framing,
    speed: f64,
    /// The frame on show.
    at: usize,
    shown: Option<Arc<RenderImage>>,
    /// How much is sent, while sending.
    sent: Option<f32>,
    playing: Task<()>,
    _watch: Subscription,
}

impl Picture {
    pub fn new(kb: Entity<Keyboard>, cx: &mut Context<Self>) -> Self {
        Self {
            _watch: cx.observe(&kb, |_, _, cx| cx.notify()),
            kb,
            frames: Arc::default(),
            name: SharedString::default(),
            framing: Framing::default(),
            speed: DEFAULT_SPEED,
            at: 0,
            shown: None,
            sent: None,
            playing: Task::ready(()),
        }
    }

    fn choose(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = chosen.await {
                let _ = this.update(cx, |this, cx| this.open(paths.into_iter().next(), cx));
            }
        })
        .detach();
    }

    fn open(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        let Some(path) = path else { return };
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let read = cx.background_spawn(async move { decode(&path) });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            let _ = this.update(cx, |this, cx| match read {
                Ok(frames) => {
                    this.frames = Arc::new(frames);
                    this.name = name.into();
                    this.framing = Framing::default();
                    this.at = 0;
                    this.play(cx);
                    this.show(cx);
                }
                Err(_) => this.kb.update(cx, |kb, cx| kb.say("この画像は開けませんでした。PNG、JPEG、GIF、WebPを試してください", true, cx)),
            });
        })
        .detach();
    }

    /// Runs the frames at the speed the screen will.
    fn play(&mut self, cx: &mut Context<Self>) {
        if self.frames.len() < 2 {
            self.playing = Task::ready(());
            return;
        }
        let pause = Duration::from_millis((11 - self.speed as u64) * 40);
        self.playing = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(pause).await;
                let next = this.update(cx, |this, cx| {
                    this.at = (this.at + 1) % this.frames.len();
                    this.show(cx);
                });
                if next.is_err() {
                    break;
                }
            }
        });
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        let Some(frame) = self.frames.get(self.at) else { return };
        let mut shown = DynamicImage::from(draw(frame, self.framing)).into_rgba8();
        // GPUI takes blue first.
        shown.pixels_mut().for_each(|p| p.0.swap(0, 2));
        let old = self.shown.replace(Arc::new(RenderImage::new(vec![Frame::new(shown)])));
        if let Some(old) = old {
            cx.drop_image(old, None);
        }
        cx.notify();
    }

    fn frame(&mut self, change: impl FnOnce(&mut Framing), cx: &mut Context<Self>) {
        let Some(first) = self.frames.first() else { return };
        change(&mut self.framing);
        self.framing = self.framing.within(first);
        self.show(cx);
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        self.sent = Some(0.);
        let (frames, framing, speed) = (self.frames.clone(), self.framing, self.speed as u8);
        let (tx, mut progress) = futures::channel::mpsc::unbounded();
        let this = cx.weak_entity();
        self.kb.update(cx, |kb, cx| {
            kb.attempt(
                cx,
                move |core| core.send_picture(&pixels(&frames, framing), speed, |part| drop(tx.unbounded_send(part))),
                |kb, (), cx| kb.say("ディスプレイに送りました", false, cx),
            )
        });
        // The channel closes when the sending ends, whether or not it worked.
        cx.spawn(async move |_, cx| {
            while let Some(part) = progress.next().await {
                let _ = this.update(cx, |this, cx| {
                    this.sent = Some(part);
                    cx.notify();
                });
            }
            let _ = this.update(cx, |this, cx| {
                this.sent = None;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn restore(&mut self, cx: &mut Context<Self>) {
        self.kb.update(cx, |kb, cx| kb.attempt(cx, |core| core.restore_picture(), |kb, (), cx| kb.say("はじめの画面に戻しました", false, cx)));
    }

    fn stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let accent = look(cx).p.accent;
        // Scaled from the screen's pixels to the height there is.
        let (width, height) = (px(W * 1.25), px(H * 1.25));
        let around = |color: gpui::Hsla| BoxShadow::new(px(0.), px(0.), color).spread_radius(px(5.));
        let radius = px(CORNER * 1.25);
        let this = cx.entity();
        div()
            .id("stage")
            .relative()
            .flex_none()
            .w(width)
            .h(height)
            .rounded(radius)
            .bg(rgb(0x07090b))
            .text_color(white())
            .shadow(vec![around(rgb(0x15181b).into()), BoxShadow::new(px(0.), px(6.), black().opacity(0.25)).blur_radius(px(9.)).spread_radius(px(5.))])
            .drag_over::<ExternalPaths>(move |s, _, _, _| s.shadow(vec![around(accent)]))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| this.open(paths.paths().first().cloned(), cx)))
            .map(|el| match self.shown.clone() {
                Some(shown) => el
                    .child(img(shown).absolute().size_full().rounded(radius))
                    // The last column cannot be seen on the real screen.
                    .child(div().absolute().top(radius).bottom(radius).right_0().w(relative(1. / W)).bg(rgb(0x15181b)))
                    .child(drag_area("place", CursorStyle::OpenHand, move |d, _, cx| {
                        let scale = W / d.area.width.as_f32();
                        this.update(cx, |this, cx| {
                            this.frame(
                                |f| {
                                    f.x += d.moved.x.as_f32() * scale;
                                    f.y += d.moved.y.as_f32() * scale;
                                },
                                cx,
                            )
                        });
                    })),
                None => el.child(
                    clickable("open", cx)
                        .absolute()
                        .inset_0()
                        .rounded(radius)
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .on_click(cx.listener(|this, _, _, cx| this.choose(cx)))
                        .child("ここに画像かGIFをドロップ")
                        .child("またはクリックして選ぶ"),
                ),
            })
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        self.playing = Task::ready(());
    }
}

impl Render for Picture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.kb.read(cx).busy;
        let restore = button("はじめの画面に戻す").disabled(busy).on_click(cx.listener(|this, _, _, cx| this.restore(cx)));
        let side = stack(cx).w(px(480.)).flex_none();
        let side = if self.frames.is_empty() {
            side.child(heading("好きな画像をディスプレイに映す", cx))
                .child(note(format!("PNG、JPEG、GIF、WebPを使えます。ディスプレイの大きさ（{W}×{H}）に合わせて切り抜きます。"), cx))
                .child(div().flex().child(restore))
        } else {
            let count = self.frames.len();
            let seconds = count * 50;
            let time = if seconds < 60 { format!("{seconds}秒") } else { format!("{}分", (seconds + 30) / 60) };
            let moving = if count > 1 { format!("動く画像は{MAX_FRAMES}コマまでに間引きます（いま{count}コマ）。") } else { String::new() };
            let (zoom, speed) = (cx.entity(), cx.entity());
            side.child(
                row(cx)
                    .child(heading(self.name.clone(), cx).flex_1().min_w_0().truncate())
                    .child(button("別の画像").disabled(self.sent.is_some()).on_click(cx.listener(|this, _, _, cx| this.choose(cx)))),
            )
            .child(
                slider("拡大", f64::from(self.framing.zoom), (1., 4., 0.01), move |v, _, cx| zoom.update(cx, |this, cx| this.frame(|f| f.zoom = v as f32, cx)))
                    .unit("倍")
                    .reset(1.),
            )
            .when(count > 1, |el| {
                el.child(
                    slider("再生の速さ", self.speed, (1., 10., 1.), move |v, _, cx| {
                        speed.update(cx, |this, cx| {
                            this.speed = v;
                            this.play(cx);
                            cx.notify();
                        })
                    })
                    .reset(DEFAULT_SPEED),
                )
            })
            .child(note(
                format!("画像をドラッグして位置を決めます。右端の1ピクセルは実機では見えないため、プレビューでも隠しています。{moving}Bluetoothで送るため、およそ{time}かかります。"),
                cx,
            ))
            .map(|el| match self.sent {
                None => el.child(
                    row(cx).child(button("ディスプレイに送る").main().disabled(busy).on_click(cx.listener(|this, _, _, cx| this.send(cx)))).child(restore),
                ),
                Some(part) => {
                    let p = look(cx).p;
                    let bar = div().flex_1().h(px(8.)).rounded(px(4.)).bg(p.line).child(div().h_full().w(relative(part)).rounded(px(4.)).bg(p.accent));
                    let text = if part > 0. { format!("{:.0}%", part * 100.) } else { "ディスプレイを探しています".into() };
                    el.child(row(cx).child(bar).child(text)).child(note("終わるまで、キーボードの電源を切らないでください。", cx))
                }
            })
        };
        div().flex().size_full().gap(px(36.)).child(self.stage(cx)).child(side)
    }
}
