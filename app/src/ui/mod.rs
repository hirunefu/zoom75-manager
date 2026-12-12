//! The window.
mod board;
mod input;
mod keys;
mod light;
mod look;
mod macros;
mod picture;
mod profiles;
mod screen;
mod studio;
mod widgets;

use crate::{
    core::Core,
    keyboard::{Keyboard, Link, Listen},
    layout::{self, Spot},
    system::{self, Physical},
};
use board::{Board, BoardEvent};
use futures::StreamExt;
use gpui::{
    Animation, AnimationExt, AnyView, App, Bounds, BoxShadow, ClickEvent, Context, Entity, FocusHandle, Global, GraphicalEnvironment, Hsla, KeyBinding, KeyDownEvent, PathBuilder, Pixels, Role,
    SharedString, StyleRefinement, Subscription, TitlebarOptions, Window, WindowBounds, WindowControlArea, WindowHandle, WindowOptions, WindowingRequest, actions, black, canvas, div, point,
    prelude::*, px, relative, rgb, size, white,
};
use look::look;
use std::{borrow::Cow, sync::Arc, time::Duration};
use widgets::button;

const HEADER: f32 = 48.;

const FONTS: [&[u8]; 4] = [
    include_bytes!("../../assets/fonts/GenInterfaceJP-Regular.ttf"),
    include_bytes!("../../assets/fonts/GenInterfaceJP-Medium.ttf"),
    include_bytes!("../../assets/fonts/GenInterfaceJP-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/MartianMono.ttf"),
];

actions!(window, [Next, Previous]);

struct Shell {
    core: Arc<Core>,
    window: Option<WindowHandle<Root>>,
    fonts: bool,
}
impl Global for Shell {}

pub fn init(core: Arc<Core>, cx: &mut App) {
    look::init(core.clone(), cx);
    input::bind(cx);
    cx.bind_keys([KeyBinding::new("tab", Next, None), KeyBinding::new("shift-tab", Previous, None)]);
    cx.set_global(Shell { core, window: None, fonts: false });
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.global_mut::<Shell>().window = None;
            cx.request_windowing(WindowingRequest::Headless).detach_and_log_err(cx);
            cx.spawn(async |cx| {
                // The GPU's threads take a moment to let go.
                cx.background_executor().timer(Duration::from_secs(2)).await;
                cx.update(|cx| {
                    if cx.windows().is_empty() {
                        system::trim_memory();
                    }
                });
            })
            .detach();
        }
    })
    .detach();

    let (tx, mut keys) = futures::channel::mpsc::unbounded::<Physical>();
    system::watch_keys(tx);
    cx.spawn(async move |cx| {
        while let Some(key) = keys.next().await {
            cx.update(|cx| {
                if let Some(window) = cx.global::<Shell>().window {
                    let _ = window.update(cx, |root, _, cx| root.kb.update(cx, |kb, cx| kb.press(key, cx)));
                }
            });
        }
    })
    .detach();
}

/// Brings the window to the front, opening it if it is closed.
pub fn show(cx: &mut App) {
    if let Some(window) = cx.global::<Shell>().window
        && window.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return;
    }
    if cx.graphical_environment().is_none() {
        cx.request_windowing(WindowingRequest::Windowed(GraphicalEnvironment::detect())).detach_and_log_err(cx);
    }
    // The text system keeps a copy of the fonts, which a hidden app has no use for.
    if !std::mem::replace(&mut cx.global_mut::<Shell>().fonts, true)
        && let Err(e) = cx.text_system().add_fonts(FONTS.map(Cow::Borrowed).into())
    {
        eprintln!("fonts: {e}");
    }
    let core = cx.global::<Shell>().core.clone();
    let bounds = Bounds::centered(None, size(px(1320.), px(900.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(1000.), px(720.))),
        titlebar: Some(TitlebarOptions { title: Some("ZOOM75 Manager".into()), appears_transparent: true, ..Default::default() }),
        ..Default::default()
    };
    let opening = cx.open_window(options, |window, cx| cx.new(|cx| Root::new(core, window, cx)));
    cx.spawn(async move |cx| match opening.await {
        Ok(window) => cx.update(|cx| {
            cx.global_mut::<Shell>().window = Some(window);
            let _ = window.update(cx, |_, window, _| window.activate_window());
        }),
        Err(e) => eprintln!("window: {e}"),
    })
    .detach();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Keys,
    Light,
    Screen,
    Macros,
    Profiles,
    Studio,
}

const MODES: [(Mode, &str); 6] =
    [(Mode::Keys, "配列"), (Mode::Light, "ライト"), (Mode::Screen, "ディスプレイ"), (Mode::Macros, "マクロ"), (Mode::Profiles, "保存"), (Mode::Studio, "見た目")];

struct Root {
    core: Arc<Core>,
    kb: Entity<Keyboard>,
    focus: FocusHandle,
    mode: Mode,
    panel: AnyView,
    board: Entity<Board>,
    _watch: [Subscription; 4],
}

impl Root {
    fn new(core: Arc<Core>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let kb = cx.new(|cx| Keyboard::new(core.clone(), cx));
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let board = cx.new(|cx| Board::new(kb.clone(), cx));
        let watch = [
            cx.observe(&kb, |_, _, cx| cx.notify()),
            cx.subscribe_in(&board, window, |this, _, e, window, cx| match e {
                BoardEvent::Screen => this.go(Mode::Screen, window, cx),
                BoardEvent::Key if !matches!(this.mode, Mode::Keys | Mode::Studio) => this.go(Mode::Keys, window, cx),
                BoardEvent::Key => {}
            }),
            cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.kb.update(cx, |kb, cx| kb.let_go(cx));
                }
            }),
            // Keeps the shortcuts working after the focused control is gone.
            cx.on_focus_lost(window, |this, window, cx| this.focus.clone().focus(window, cx)),
        ];
        let panel = panel(Mode::Keys, &core, &kb, window, cx);
        Self { core, kb, focus, mode: Mode::Keys, panel, board, _watch: watch }
    }

    fn go(&mut self, to: Mode, window: &mut Window, cx: &mut Context<Self>) {
        if self.mode == to {
            return;
        }
        self.mode = to;
        self.kb.update(cx, |kb, cx| {
            kb.listen(Listen::No, cx);
            if to != Mode::Keys {
                kb.select(None, cx);
            }
        });
        self.panel = panel(to, &self.core, &self.kb, window, cx);
        cx.notify();
    }

    fn key_down(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if window.context_stack().iter().any(|c| c.contains(input::CONTEXT)) {
            return;
        }
        let (key, m) = (e.keystroke.key.as_str(), e.keystroke.modifiers);
        let mode = self.mode;
        self.kb.update(cx, |kb, cx| match (m.control, key) {
            (true, "z" | "y") => {
                let back = key == "z" && !m.shift;
                match (mode, back) {
                    (Mode::Studio, _) => look::restyle(cx, |t| t.step(back)),
                    (_, true) => kb.undo(cx),
                    (_, false) => kb.redo(cx),
                }
            }
            (true, "s") => kb.write(cx),
            (false, "escape") => kb.select(None, cx),
            (false, "left" | "right" | "up" | "down") => {
                let (dx, dy) = match key {
                    "left" => (-1., 0.),
                    "right" => (1., 0.),
                    "up" => (0., -1.),
                    _ => (0., 1.),
                };
                let to = match kb.selected {
                    Some(from) => layout::beside(from, dx, dy).or(Some(from)),
                    None => (mode == Mode::Keys).then_some(Spot { row: 0, col: 0 }),
                };
                kb.select(to, cx);
            }
            _ => {}
        });
    }

    fn header(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let p = look.p;
        let kb = self.kb.read(cx);
        let (link, online) = match kb.link {
            Link::Connecting => ("接続中", false),
            Link::Online => ("USB接続", true),
            Link::Offline => ("未接続", false),
        };
        let notice = kb.notice.clone().map(|n| {
            let (bg, ink) = if n.bad { (rgb(0xb3261e).into(), white()) } else { (p.ink, p.desk) };
            div()
                .relative()
                .px_3()
                .py_1()
                .rounded(look.radius())
                .bg(bg)
                .text_color(ink)
                .font(look.font(500.))
                .line_height(relative(1.35))
                .child(SharedString::from(n.text))
                .with_animation(("notice", n.id), Animation::new(Duration::from_millis(260)).with_easing(gpui::ease_out_quint()), |el, t| {
                    el.top(px(-30. * (1. - t))).opacity(t)
                })
        });
        let tabs = MODES.map(|(mode, title)| {
            let on = self.mode == mode;
            widgets::clickable(title, cx)
                .role(Role::Tab)
                .aria_label(title)
                .aria_selected(on)
                .px(px(14.))
                .py(px(5.))
                .rounded(look.radius())
                .font(look.font(500.))
                .map(|el| if on { el.bg(p.ink).text_color(p.desk) } else { el.text_color(p.muted).hover(|s| s.text_color(p.ink)) })
                .on_click(cx.listener(move |this, _, window, cx| this.go(mode, window, cx)))
                .child(title)
        });
        let hover = look.tint(0.1);
        let control = |id: &'static str, name: &'static str, area: WindowControlArea, shape: fn(&mut PathBuilder, Bounds<Pixels>)| {
            let hover = if area == WindowControlArea::Close { rgb(0xc42b1c).into() } else { hover };
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(name)
                .window_control_area(area)
                .occlude()
                .w(px(46.))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .hover(move |s| s.bg(hover))
                .child(line_icon(p.ink, shape))
        };
        let state = div()
            .flex()
            .items_center()
            .gap(px(7.))
            .mr(px(14.))
            .text_color(p.muted)
            .child(div().size(px(8.)).rounded(px(4.)).map(|el| if online { el.bg(rgb(0x2fa866)) } else { el.border_2().border_color(p.muted) }))
            .child(link);
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(HEADER))
            .pl(px(22.))
            .window_control_area(WindowControlArea::Drag)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(18.))
                    .pr(px(18.))
                    .child(div().font(look.legend(600.)).text_size(px(15.)).child("ZOOM75"))
                    .child(div().id("status").role(Role::Status).min_w_0().children(notice)),
            )
            .child(div().flex().flex_none().gap(px(2.)).occlude().children(tabs))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .h_full()
                    .items_center()
                    .justify_end()
                    .child(state)
                    .child(control("min", "最小化", WindowControlArea::Min, |b, r| {
                        b.move_to(point(r.left(), r.center().y));
                        b.line_to(point(r.right(), r.center().y));
                    }))
                    .child(control("max", if window.is_maximized() { "元の大きさに戻す" } else { "最大化" }, WindowControlArea::Max, |b, r| {
                        b.add_polygon(&[r.origin, r.top_right(), r.bottom_right(), r.bottom_left()], true);
                    }))
                    .child(control("close", "閉じる", WindowControlArea::Close, |b, r| {
                        b.move_to(r.origin);
                        b.line_to(r.bottom_right());
                        b.move_to(r.top_right());
                        b.line_to(r.bottom_left());
                    })),
            )
    }

    fn layers(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let p = look.p;
        let kb = self.kb.read(cx);
        let layers = (0..6u8).map(|l| {
            let on = kb.layer == l;
            let ink = if on { p.accent_ink } else { p.muted };
            widgets::clickable(("layer", l as usize), cx)
                .aria_label(format!("レイヤー{l}"))
                .aria_selected(on)
                .relative()
                .flex()
                .w(px(30.))
                .h_full()
                .items_center()
                .justify_center()
                .rounded(look.radius())
                .font(look.font(600.))
                .text_color(ink)
                .map(|el| if on { el.bg(p.accent) } else { el.hover(|s| s.bg(look.tint(0.08))) })
                .when(kb.layer_edited(l), |el| el.child(div().absolute().top(px(2.)).right(px(2.)).size(px(6.)).rounded(px(3.)).bg(ink)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.kb.update(cx, |kb, cx| {
                        kb.layer = l;
                        cx.notify();
                    })
                }))
                .child(l.to_string())
        });
        div()
            .flex()
            .flex_none()
            .h(px(28.))
            .items_center()
            .justify_center()
            .gap(px(3.))
            .child(div().mr_2().text_color(p.muted).child("レイヤー"))
            .children(layers)
    }

    /// What is not written yet, over the bottom of the keyboard.
    fn float(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let look = look(cx);
        let kb = self.kb.read(cx);
        let offline = kb.link == Link::Offline;
        if !offline && !kb.pending() {
            return None;
        }
        let shade = |y: f32, blur: f32, a: f32| BoxShadow::new(px(0.), px(y), black().opacity(a)).blur_radius(px(blur));
        let bar = div()
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .p(px(6.))
            .pl(px(16.))
            .min_h(px(44.))
            .rounded(look.radius() + px(6.))
            .bg(look.p.panel)
            .shadow(vec![shade(1., 1., 0.14), shade(10., 14., 0.16)])
            .whitespace_nowrap()
            .occlude();
        let act = |f: fn(&mut Keyboard, &mut Context<Keyboard>)| {
            let kb = self.kb.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| kb.update(cx, f)
        };
        let bar = if offline {
            bar.pr(px(16.)).child("ZOOM75が見つかりません。USBケーブルをつなぐと自動で読み込みます。")
        } else {
            let what = match kb.change_count() {
                0 => "マクロを変更（未書き込み）".to_owned(),
                n => format!("{n}個のキーを変更（未書き込み）"),
            };
            let write = button(if kb.busy { "書き込み中" } else { "キーボードに書き込む" }).id("write").main().disabled(kb.busy || kb.link != Link::Online);
            bar.child(div().mr(px(10.)).child(what))
                .child(button("戻す").disabled(!kb.can_undo()).on_click(act(Keyboard::undo)))
                .child(button("すべて取り消す").on_click(act(Keyboard::discard)))
                .child(write.on_click(act(Keyboard::write)))
        };
        let rise = Animation::new(Duration::from_millis(300)).with_easing(gpui::ease_out_quint());
        let bar = bar.with_animation(("float", offline as usize), rise, |el, t| el.top(px(30. * (1. - t))).opacity(t));
        Some(div().absolute().bottom(px(12.)).left_0().right_0().flex().justify_center().child(bar))
    }
}

/// A 10 pixel line drawing.
fn line_icon(color: Hsla, shape: fn(&mut PathBuilder, Bounds<Pixels>)) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let mut path = PathBuilder::stroke(px(1.));
            shape(&mut path, bounds);
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(10.))
}

fn panel(mode: Mode, core: &Arc<Core>, kb: &Entity<Keyboard>, window: &mut Window, cx: &mut App) -> AnyView {
    let kb = kb.clone();
    match mode {
        Mode::Keys => cx.new(|cx| keys::Keys::new(kb, window, cx)).into(),
        Mode::Light => cx.new(|cx| light::Light::new(kb, cx)).into(),
        Mode::Screen => cx.new(|cx| screen::Screen::new(core.clone(), kb, cx)).into(),
        Mode::Macros => cx.new(|cx| macros::Macros::new(kb, window, cx)).into(),
        Mode::Profiles => cx.new(|cx| profiles::Profiles::new(kb, window, cx)).into(),
        Mode::Studio => cx.new(|cx| studio::Studio::new(kb, window, cx)).into(),
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let dock = px(300. * (0.6 + 0.4 * look.t.density as f32));
        let filled = StyleRefinement::default().size_full();
        let middle = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(14.))
            .pt(px(4.))
            .px(px(40.))
            .pb(px(62.))
            .child(self.layers(cx))
            .child(div().flex_1().min_h_0().child(self.board.clone()))
            .children(self.float(cx));
        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(|_: &Next, window, cx| window.focus_next(cx))
            .on_action(|_: &Previous, window, cx| window.focus_prev(cx))
            .flex()
            .flex_col()
            .size_full()
            .bg(look.p.desk)
            .text_color(look.p.ink)
            .font(look.font(400.))
            .text_size(look.em(1.))
            .line_height(relative(1.5))
            .child(self.header(window, cx))
            .child(middle)
            .child(div().flex_none().h(dock).bg(look.p.panel).border_t_1().border_color(look.p.line).child(self.panel.clone().cached(filled)))
    }
}
