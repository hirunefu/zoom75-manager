//! The keyboard, drawn the size the window allows.
use super::{look::look, widgets::tip};
use crate::{
    effects,
    keyboard::{Keyboard, Link},
    keycodes::describe,
    layout::{HEIGHT, KEYS, Kind, SCREEN, Spot, WIDTH},
    theme::{Color, Place, Tokens, color, lighter},
};
use gpui::{
    Background, Bounds, BoxShadow, Context, Corners, Entity, EventEmitter, FontWeight, Hsla, Pixels, Role, SharedString, SpringState, StyleRefinement, Subscription, Task, Window,
    black, canvas, container_query, div, hsla, linear_color_stop, linear_gradient, point, prelude::*, px, relative, rgb, size, white,
};
use std::time::{Duration, Instant};

pub enum BoardEvent {
    /// A key was chosen.
    Key,
    Screen,
}

pub struct Board {
    kb: Entity<Keyboard>,
    glow: Entity<Glow>,
    caps: Entity<Caps>,
    _watch: [Subscription; 2],
    _clock: Task<()>,
}

impl EventEmitter<BoardEvent> for Board {}

impl Board {
    pub fn new(kb: Entity<Keyboard>, cx: &mut Context<Self>) -> Self {
        let caps = cx.new(|cx| Caps::new(kb.clone(), cx));
        let watch = [cx.observe(&kb, |_, _, cx| cx.notify()), cx.subscribe(&caps, |_, _, _: &Picked, cx| cx.emit(BoardEvent::Key))];
        let clock = cx.spawn(async move |this, cx| {
            loop {
                let second = chrono::Timelike::second(&chrono::Local::now());
                cx.background_executor().timer(Duration::from_secs((60 - second.min(59)).into())).await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        Self { glow: cx.new(|cx| Glow::new(kb.clone(), cx)), caps, kb, _watch: watch, _clock: clock }
    }

    /// The keyboard's 2U screen.
    fn screen(&self, u: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let r = self.kb.read(cx).readings.clone().unwrap_or_default();
        let show = |v: Option<u8>| v.map_or("--".to_owned(), |v| v.to_string());
        let frame = |color: Hsla, width: f32| vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(width)).inset()];
        let accent = look.p.accent;
        let (x, y, w) = SCREEN;
        div()
            .id("screen")
            .role(Role::Button)
            .aria_label("ディスプレイ")
            .absolute()
            .left(u * x)
            .top(u * y)
            .w(u * w)
            .h(u)
            .p(px(look.t.gap as f32 / 2.))
            .cursor_pointer()
            .on_click(cx.listener(|_, _, _, cx| cx.emit(BoardEvent::Screen)))
            .child(
                div()
                    .id("glass")
                    .flex()
                    .flex_col()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .rounded(u * 0.105)
                    .bg(rgb(0x07090b))
                    .shadow(frame(white().opacity(0.16), 1.))
                    .hover(|s| s.shadow(frame(accent, 2.)))
                    .text_color(white())
                    .line_height(relative(1.2))
                    .child(div().font_weight(FontWeight(600.)).text_size(u * 0.27).child(chrono::Local::now().format("%H:%M").to_string()))
                    .child(div().text_size(u * 0.15).opacity(0.8).child(format!("{}° {}%", show(r.gpu_temp), show(r.cpu_load)))),
            )
    }
}

impl Render for Board {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        container_query(move |room, _, cx| {
            let t = look(cx).t;
            let lit = this.read(cx).kb.read(cx).rgb.is_some_and(|rgb| rgb.effect > 0);
            let bezel = px(t.bezel as f32);
            let width = (room.width - bezel * 2.).min((room.height - bezel * 2.) * (WIDTH / HEIGHT)).max(px(160.));
            let u = width / WIDTH;
            let radius = t.radius as f32;
            let [l, c, h] = t.case;
            let well = color(lighter([if lit { l.min(0.36) } else { l }, c, h], -0.14), 1.);
            let case = linear_gradient(t.light as f32, linear_color_stop(color(lighter(t.case, 0.05), 1.), 0.), linear_color_stop(color(t.case, 1.), 0.6));
            let dark = |y: f32, blur: f32, spread: f32, alpha: f64| {
                BoxShadow::new(px(0.), px(y), black().opacity(alpha as f32)).blur_radius(px(blur)).spread_radius(px(spread))
            };
            let fill = StyleRefinement::default().absolute().size_full();
            let (glow, caps) = { let b = this.read(cx); (b.glow.clone(), b.caps.clone()) };
            let screen = this.update(cx, |b, cx| b.screen(u, cx).into_any_element());
            let board = div()
                .relative()
                .w(width)
                .h(u * HEIGHT)
                .rounded(px(radius))
                .bg(well)
                .shadow(vec![
                    BoxShadow::new(px(0.), px(0.), well).spread_radius(px(5.)),
                    dark(2., 4., 0., if lit { 0.5 } else { 0.35 }).inset(),
                ])
                .child(gpui::AnyView::from(glow).cached(fill.clone()))
                .child(gpui::AnyView::from(caps).cached(fill))
                .child(screen);
            div().flex().size_full().items_center().justify_center().child(
                div()
                    .flex_none()
                    .p(bezel)
                    .rounded(bezel * 0.5 + px(radius + 4.))
                    .bg(case)
                    .shadow(vec![
                        BoxShadow::new(px(0.), px(1.), white().opacity(0.25)).inset(),
                        dark(0., 0., 1., 0.12).inset(),
                        dark(2., 1.5, 0., t.shadow * 0.5),
                        dark(22., 22., -14., t.shadow),
                    ])
                    .child(board),
            )
        })
        .size_full()
    }
}

const FRAME: Duration = Duration::from_millis(33);

/// The keyboard's lighting, under the keys.
struct Glow {
    kb: Entity<Keyboard>,
    _watch: Subscription,
    next: Task<()>,
}

impl Glow {
    fn new(kb: Entity<Keyboard>, cx: &mut Context<Self>) -> Self {
        Self { _watch: cx.observe(&kb, |_, _, cx| cx.notify()), kb, next: Task::ready(()) }
    }
}

impl Render for Glow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let kb = self.kb.read(cx);
        let now = kb.seconds();
        let rgb = kb.rgb.filter(|rgb| rgb.effect > 0 && rgb.brightness > 0);
        let moving = rgb.is_some_and(|rgb| if effects::reacts(rgb.effect) { kb.hits.iter().any(|h| now - h.at < 4.) } else { !effects::still(rgb.effect) });
        let lights: Vec<_> = rgb.into_iter().flat_map(|rgb| effects::lights(rgb, now, &kb.hits)).collect();
        if moving {
            self.next = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(FRAME).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            });
        }
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let u = bounds.size.width / WIDTH;
                for (key, h, s, v) in lights {
                    let under = Bounds::new(bounds.origin + point(u * key.x, u * key.y), size(u * key.w, u));
                    let light = BoxShadow::new(px(0.), px(0.), hsla(h, 1., 1. - s / 2., v)).blur_radius(px(6.));
                    window.paint_drop_shadows(under, Corners::all(px(4.)), &[light]);
                }
            },
        )
        .size_full()
    }
}

struct Picked;

/// The keys and how they move.
struct Caps {
    kb: Entity<Keyboard>,
    /// How far each key is pushed down, in pixels.
    depth: Vec<SpringState>,
    /// Until then a key stays where it is.
    hold: Vec<Instant>,
    last: Instant,
    layer: u8,
    hovered: Option<Spot>,
    clicked: Option<Spot>,
    _watch: Subscription,
}

impl EventEmitter<Picked> for Caps {}

impl Caps {
    fn new(kb: Entity<Keyboard>, cx: &mut Context<Self>) -> Self {
        let watch = cx.observe(&kb, |this, kb, cx| {
            let layer = kb.read(cx).layer;
            if layer != this.layer {
                this.ripple(layer > this.layer, cx);
                this.layer = layer;
            }
            cx.notify();
        });
        let now = Instant::now();
        Self {
            layer: kb.read(cx).layer,
            kb,
            depth: vec![SpringState::default(); KEYS.len()],
            hold: vec![now; KEYS.len()],
            last: now,
            hovered: None,
            clicked: None,
            _watch: watch,
        }
    }

    /// Changing the layer pushes all keys down and lets them go one after another.
    fn ripple(&mut self, right: bool, cx: &mut Context<Self>) {
        let t = look(cx).t;
        let now = Instant::now();
        for ((key, depth), hold) in KEYS.iter().zip(&mut self.depth).zip(&mut self.hold) {
            *depth = SpringState { position: t.travel as f32 * 1.6, velocity: 0. };
            let units = if right { key.x } else { WIDTH - key.x };
            *hold = now + Duration::from_secs_f32(units * t.stagger as f32 / 1000.);
        }
    }

    /// Moves the keys on to now, and returns whether any is still moving.
    fn step(&mut self, t: &Tokens, cx: &Context<Self>) -> bool {
        let now = Instant::now();
        // A pause between animations is not time to animate through.
        let dt = (now - self.last).as_secs_f32().min(0.04);
        self.last = now;
        let spring = t.spring();
        let kb = self.kb.read(cx);
        let mut moving = false;
        for ((key, depth), hold) in KEYS.iter().zip(&mut self.depth).zip(&self.hold) {
            let pressed = self.clicked == Some(key.spot) || kb.is_down(key.spot);
            let target = if pressed {
                t.travel as f32
            } else if self.hovered == Some(key.spot) {
                -1.5
            } else {
                0.
            };
            if cx.reduce_motion() {
                *depth = SpringState { position: target, velocity: 0. };
            } else if *hold > now {
                moving = true;
            } else if pressed {
                // A finger is faster than the spring.
                depth.position += (target - depth.position) * (1. - (-dt * 60.).exp());
                depth.velocity = 0.;
                moving |= (target - depth.position).abs() > 0.05;
            } else if spring.is_settled(*depth, target, 0.05) {
                *depth = SpringState { position: target, velocity: 0. };
            } else {
                *depth = spring.step(*depth, target, dt);
                moving = true;
            }
        }
        moving
    }
}

struct CapPaint {
    base: Color,
    ink: Hsla,
    side: Background,
    top: Background,
}

impl CapPaint {
    fn new(base: Color, ink: Color, t: &Tokens) -> Self {
        let stop = |by: f64, at: f32| linear_color_stop(color(lighter(base, by), 1.), at);
        Self {
            base,
            ink: color(ink, 1.),
            side: linear_gradient(180., stop(-0.04, 0.), stop(-0.17, 1.)),
            top: linear_gradient(t.light as f32, stop(0.06 * t.dish, 0.), stop(-0.12 * t.dish, 1.)),
        }
    }
}

impl Render for Caps {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = look(cx).t;
        if self.step(&t, cx) {
            window.request_animation_frame();
        }
        let this = cx.entity();
        container_query(move |room, _, cx| this.update(cx, |this, cx| this.keys(room.width / WIDTH, &t, cx))).size_full()
    }
}

impl Caps {
    fn keys(&self, u: Pixels, t: &Tokens, cx: &mut Context<Self>) -> gpui::Div {
        let legend = look(cx).legend(t.legend_weight);
        let paints = [
            CapPaint::new(t.alpha, t.alpha_ink, t),
            CapPaint::new(t.modifier, t.mod_ink, t),
            CapPaint::new(t.accent, t.accent_ink, t),
        ];
        let radius = px(t.radius as f32);
        let skirt = t.skirt as f32;
        let letter = u * (t.legend_size as f32 / 62.);
        let shadow = vec![BoxShadow::new(px(0.), px(2.), black().opacity(t.shadow as f32)).blur_radius(px(1.5))];
        let shine = vec![BoxShadow::new(px(0.), px(1.), white().opacity((0.1 + 0.4 * t.dish) as f32)).inset()];
        let kb = self.kb.read(cx);
        let keys: Vec<_> = KEYS
            .iter()
            .zip(&self.depth)
            .enumerate()
            .map(|(i, (key, depth))| {
                let spot = key.spot;
                let paint = &paints[match key.kind {
                    Kind::Alpha => 0,
                    Kind::Mod => 1,
                    Kind::Accent => 2,
                }];
                let (code, inherited) = kb.effective(spot);
                let label = describe(code);
                let name = SharedString::from(label.name);
                let letters = label.cap.chars().count();
                let letter = letter * if letters > 5 { 0.62 } else if letters > 3 { 0.78 } else { 1. };
                let faded = |part: f32| if inherited { 0.32 } else { part };
                let top = div()
                    .absolute()
                    .top(px(1.))
                    .left(px(skirt * 0.7))
                    .right(px(skirt * 0.7))
                    .bottom(px(skirt))
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded((radius - px(1.)).max(px(2.)))
                    .bg(paint.top)
                    .shadow(shine.clone())
                    .text_color(paint.ink)
                    .whitespace_nowrap()
                    .map(|el| match t.legend_place {
                        Place::Corner => el.px(u * 0.1).py(u * 0.06),
                        Place::Center => el.items_center().justify_center(),
                    })
                    .child(div().text_size(letter).opacity(faded(1.)).child(label.cap))
                    .children(label.sub.map(|sub| div().text_size(px(t.legend_size as f32 / 62. * 0.62) * u.as_f32()).opacity(faded(0.75)).child(sub)));
                let mut cap = div()
                    .relative()
                    .top(px(depth.position))
                    .size_full()
                    .rounded(radius)
                    .bg(paint.side)
                    .shadow(shadow.clone())
                    .child(top);
                if kb.selected == Some(spot) {
                    let outline = if key.kind == Kind::Accent { paints[0].base } else { t.accent };
                    cap = cap.child(
                        div()
                            .absolute()
                            .top(px(-4.))
                            .left(px(-4.))
                            .right(px(-4.))
                            .bottom(px(-4.))
                            .rounded(radius + px(4.))
                            .border(px(3.))
                            .border_color(color(outline, 1.)),
                    );
                }
                if kb.edited(spot) {
                    cap = cap.child(
                        div()
                            .absolute()
                            .top(px(3.5))
                            .right(px(skirt * 0.7 + 2.5))
                            .size((u * 0.17).min(px(11.)))
                            .rounded_full()
                            .border(px(1.5))
                            .border_color(color(paint.base, 1.))
                            .bg(color(if key.kind == Kind::Accent { t.accent_ink } else { t.accent }, 1.)),
                    );
                }
                div()
                    .id(("key", i))
                    .role(Role::Button)
                    .aria_label(name.clone())
                    .absolute()
                    .left(u * key.x)
                    .top(u * key.y)
                    .w(u * key.w)
                    .h(u)
                    .p(px(t.gap as f32 / 2.))
                    .cursor_pointer()
                    // Until the keys are read, every one would say that it does nothing.
                    .when(kb.link == Link::Online, |el| el.tooltip(tip(name)))
                    .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                        if *over {
                            this.hovered = Some(spot);
                        } else if this.hovered == Some(spot) {
                            this.hovered = None;
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            this.clicked = Some(spot);
                            this.kb.update(cx, |kb, cx| kb.hit(key, cx));
                            cx.notify();
                        }),
                    )
                    .capture_any_mouse_up(cx.listener(|this, _, _, cx| {
                        if this.clicked.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.emit(Picked);
                        this.kb.update(cx, |kb, cx| kb.select(Some(spot), cx));
                    }))
                    .child(cap)
            })
            .collect();
        div().relative().size_full().font(legend).line_height(relative(1.15)).children(keys)
    }
}
