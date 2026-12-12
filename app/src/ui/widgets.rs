//! The controls every screen shares.
use super::{
    input::{Input, InputEvent},
    look::look,
};
use gpui::{
    Anchor, AnyElement, App, BoxShadow, ClickEvent, Context, CursorStyle, Div, ElementId, Entity, Focusable, HitboxBehavior, Hsla, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Role, ScrollHandle, SharedString, Size, Stateful, StyleRefinement, Subscription, Toggled, Window, anchored, canvas, deferred, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px, relative, size,
};
use std::rc::Rc;

/// Drawn around the control the Tab key is on.
pub fn ring(color: Hsla) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |s| s.shadow(vec![BoxShadow::new(px(0.), px(0.), color).spread_radius(px(2.))])
}

/// Something to click, reachable with Tab.
pub fn clickable(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    div().id(id).tab_index(0).role(Role::Button).cursor_pointer().focus_visible(ring(look(cx).p.accent))
}

pub fn row(cx: &App) -> Div {
    div().flex().items_center().gap(look(cx).d(8.))
}

pub fn stack(cx: &App) -> Div {
    div().flex().flex_col().min_w_0().gap(look(cx).d(10.))
}

pub fn heading(text: impl Into<SharedString>, cx: &App) -> Div {
    let look = look(cx);
    div().flex_none().font(look.font(600.)).text_size(look.em(1.05)).child(text.into())
}

/// Explanatory text.
pub fn note(text: impl Into<SharedString>, cx: &App) -> Div {
    let look = look(cx);
    div().flex_none().max_w(look.em(42.)).text_color(look.p.muted).child(text.into())
}

pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        div().px_2().py_1().rounded(px(5.)).bg(look.p.ink).text_color(look.p.desk).font(look.font(400.)).text_size(look.em(0.9)).child(self.0.clone())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Plain,
    Main,
    On,
}

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    name: Option<SharedString>,
    tone: Tone,
    disabled: bool,
    grow: bool,
    tight: bool,
    on_click: Option<OnClick>,
}

/// Its id is its label, unless [`Button::id`] gives another.
pub fn button(label: impl Into<SharedString>) -> Button {
    let label = label.into();
    Button { id: label.clone().into(), label, name: None, tone: Tone::Plain, disabled: false, grow: false, tight: false, on_click: None }
}

impl Button {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// For screen readers, when the label is a symbol.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn main(mut self) -> Self {
        self.tone = Tone::Main;
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.tone = if on { Tone::On } else { Tone::Plain };
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn grow(mut self) -> Self {
        self.grow = true;
        self
    }

    pub fn tight(mut self) -> Self {
        self.tight = true;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = look(cx);
        let p = look.p;
        let (bg, hover, ink) = match self.tone {
            Tone::Plain => (look.tint(0.09), look.tint(0.16), p.ink),
            Tone::Main => (p.accent, p.accent.opacity(0.86), p.accent_ink),
            Tone::On => (p.ink, p.ink, p.desk),
        };
        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.name.unwrap_or_else(|| self.label.clone()))
            .flex()
            .flex_none()
            .justify_center()
            .px(look.d(if self.tight { 6. } else { 12. }))
            .py(look.d(5.))
            .rounded(look.radius())
            .whitespace_nowrap()
            .font(look.font(500.))
            .bg(bg)
            .text_color(ink)
            .when(self.grow, |el| el.flex_grow(1.))
            .when(self.disabled, |el| el.opacity(0.4))
            .when_some(self.on_click.filter(|_| !self.disabled), |el, f| {
                el.tab_index(0).cursor_pointer().focus_visible(ring(p.accent)).hover(|s| s.bg(hover)).active(|s| s.opacity(0.8)).on_click(f)
            })
            .child(self.label)
    }
}

/// An on/off switch with its label.
pub fn switch(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, cx: &App, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    let look = look(cx);
    let label = label.into();
    clickable(id, cx)
        .role(Role::Switch)
        .aria_label(label.clone())
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .rounded(px(10.))
        .whitespace_nowrap()
        .on_click(move |_, window, cx| change(!on, window, cx))
        .child(
            div()
                .relative()
                .flex_none()
                .w(px(34.))
                .h(px(20.))
                .rounded(px(10.))
                .bg(if on { look.p.accent } else { look.tint(0.28) })
                .child(div().absolute().top(px(2.)).left(px(if on { 16. } else { 2. })).size(px(16.)).rounded(px(8.)).bg(look.p.panel)),
        )
        .child(label)
}

/// The box around a text field.
pub fn field(input: &Entity<Input>, cx: &App) -> Div {
    let look = look(cx);
    div()
        .min_w_0()
        .px(look.d(10.))
        .py(look.d(5.))
        .border_1()
        .border_color(look.p.line)
        .rounded(look.radius())
        .bg(look.p.field)
        .child(input.clone())
}

/// A pointer dragging over an area.
pub struct Drag {
    /// Where it is, as a part of the area from its top-left corner. May leave 0..1.
    pub at: Point<f32>,
    /// How far it moved since the last report.
    pub moved: Point<Pixels>,
    pub area: Size<Pixels>,
    pub first: bool,
    pub fine: bool,
}

#[derive(IntoElement)]
pub struct DragArea {
    id: ElementId,
    cursor: CursorStyle,
    on_drag: Rc<dyn Fn(Drag, &mut Window, &mut App)>,
}

/// Fills its parent, which must be positioned, and reports drags that start on it.
pub fn drag_area(id: impl Into<ElementId>, cursor: CursorStyle, on_drag: impl Fn(Drag, &mut Window, &mut App) + 'static) -> DragArea {
    DragArea { id: id.into(), cursor, on_drag: Rc::new(on_drag) }
}

impl RenderOnce for DragArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let held = window.use_keyed_state(self.id, cx, |_, _| None::<Point<Pixels>>);
        let on_drag = self.on_drag;
        div().absolute().inset_0().cursor(self.cursor).child(
            canvas(
                |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                move |bounds, hitbox, window, _| {
                    let report = move |to: Point<Pixels>, from: Option<Point<Pixels>>, fine: bool, window: &mut Window, cx: &mut App| {
                        let at = to - bounds.origin;
                        let drag = Drag {
                            at: point(at.x / bounds.size.width, at.y / bounds.size.height),
                            moved: from.map_or(Point::default(), |from| to - from),
                            area: bounds.size,
                            first: from.is_none(),
                            fine,
                        };
                        on_drag(drag, window, cx);
                    };
                    window.on_mouse_event({
                        let (held, report) = (held.clone(), report.clone());
                        move |e: &MouseDownEvent, phase, window, cx| {
                            if phase.bubble() && e.button == MouseButton::Left && hitbox.is_hovered(window) {
                                held.update(cx, |h, _| *h = Some(e.position));
                                report(e.position, None, e.modifiers.shift, window, cx);
                            }
                        }
                    });
                    window.on_mouse_event({
                        let held = held.clone();
                        move |e: &MouseMoveEvent, phase, window, cx| {
                            let Some(from) = held.read(cx).filter(|_| phase.capture()) else { return };
                            let dragging = e.pressed_button == Some(MouseButton::Left);
                            held.update(cx, |h, _| *h = dragging.then_some(e.position));
                            if dragging {
                                report(e.position, Some(from), e.modifiers.shift, window, cx);
                            }
                        }
                    });
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                        if phase.capture() {
                            held.update(cx, |h, _| *h = None);
                        }
                    });
                },
            )
            .size_full(),
        )
    }
}

/// Colors from left to right, evenly spaced.
pub fn strip(colors: &[Hsla], radius: Pixels) -> Div {
    let last = colors.len().saturating_sub(2);
    div().flex().size_full().children(colors.windows(2).enumerate().map(move |(i, pair)| {
        div()
            .flex_1()
            .h_full()
            .when(i == 0, |el| el.rounded_l(radius))
            .when(i == last, |el| el.rounded_r(radius))
            .bg(linear_gradient(90., linear_color_stop(pair[0], 0.), linear_color_stop(pair[1], 1.)))
    }))
}

/// A slider whose label can be dragged too. Shift makes that fine, and a double click on the label resets.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    label: &'static str,
    value: f64,
    range: (f64, f64, f64),
    unit: &'static str,
    reset: Option<f64>,
    track: Option<Vec<Hsla>>,
    start: Rc<dyn Fn(&mut Window, &mut App)>,
    change: Rc<dyn Fn(f64, &mut Window, &mut App)>,
}

/// `range` is the least value, the most, and the step between values. Its id is its label, unless [`Slider::id`] gives another.
pub fn slider(label: &'static str, value: f64, range: (f64, f64, f64), change: impl Fn(f64, &mut Window, &mut App) + 'static) -> Slider {
    Slider { id: label.into(), label, value, range, unit: "", reset: None, track: None, start: Rc::new(|_, _| {}), change: Rc::new(change) }
}

impl Slider {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn unit(mut self, unit: &'static str) -> Self {
        self.unit = unit;
        self
    }

    pub fn reset(mut self, value: f64) -> Self {
        self.reset = Some(value);
        self
    }

    pub fn track(mut self, colors: Vec<Hsla>) -> Self {
        self.track = Some(colors);
        self
    }

    /// Called before the first change of a drag or a typed value.
    pub fn on_start(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.start = Rc::new(f);
        self
    }
}

type Commit = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// What a slider keeps between frames.
struct Typing {
    input: Entity<Input>,
    commit: Commit,
    /// The value while the label is dragged, before rounding.
    scrub: f64,
    _events: Subscription,
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Slider { id, label, value, range: (min, max, step), unit, reset, track, start, change } = self;
        let look = look(cx);
        let p = look.p;
        let decimals = (0..3).find(|d| (step * 10f64.powi(*d)).fract() < 1e-6).unwrap_or(3) as usize;
        let text = format!("{value:.decimals$}");
        let tidy = move |v: f64| ((v / step).round() * step).clamp(min, max);
        let sub = |part: &'static str| ElementId::from((id.clone(), part));

        let typing = window.use_keyed_state(sub("typing"), cx, |window, cx| {
            let input = cx.new(|cx| Input::new(text.clone(), "", window, cx).right_aligned());
            let events = cx.subscribe_in(&input, window, |this: &mut Typing, input, e: &InputEvent, window, cx| {
                if matches!(e, InputEvent::Submit | InputEvent::Blur) {
                    let (text, commit) = (input.read(cx).text().clone(), this.commit.clone());
                    // The change may need this state, which is in use here.
                    window.defer(cx, move |window, cx| commit(&text, window, cx));
                }
            });
            Typing { input, commit: Rc::new(|_, _, _| {}), scrub: 0., _events: events }
        });
        let input = typing.read(cx).input.clone();
        if !input.focus_handle(cx).is_focused(window) && input.read(cx).text().as_ref() != text {
            input.update(cx, |i, cx| i.set_text(text.clone(), window, cx));
        }
        let commit: Commit = {
            let (start, change, typing) = (start.clone(), change.clone(), typing.downgrade());
            Rc::new(move |typed, window, cx| {
                if let Some(v) = typed.trim().parse::<f64>().ok().filter(|v| v.is_finite() && typed != text) {
                    start(window, cx);
                    change(tidy(v), window, cx);
                }
                // Shows the value again when the text was not a number in the range.
                let _ = typing.update(cx, |_, cx| cx.notify());
            })
        };
        typing.update(cx, |t, _| t.commit = commit);

        let part = ((value - min) / (max - min)).clamp(0., 1.) as f32;
        let nudge = {
            let (start, change) = (start.clone(), change.clone());
            move |by: f64, window: &mut Window, cx: &mut App| {
                start(window, cx);
                change(tidy(value + by * step.max((max - min) / 100.)), window, cx);
            }
        };
        let bar = clickable(sub("bar"), cx)
            .role(Role::Slider)
            .aria_label(label)
            .aria_numeric_value(value)
            .aria_min_numeric_value(min)
            .aria_max_numeric_value(max)
            .relative()
            .flex_1()
            .min_w(px(60.))
            .h(px(20.))
            .rounded(px(5.))
            .on_key_down(move |e, window, cx| {
                let by = match e.keystroke.key.as_str() {
                    "left" | "down" => -1.,
                    "right" | "up" => 1.,
                    _ => return,
                };
                cx.stop_propagation();
                nudge(by, window, cx);
            })
            .child(match track {
                Some(colors) => div().absolute().left_0().right_0().top(px(6.)).h(px(8.)).child(strip(&colors, px(4.))),
                None => div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(8.5))
                    .h(px(3.))
                    .rounded(px(1.5))
                    .bg(p.line)
                    .child(div().h_full().w(relative(part)).rounded(px(1.5)).bg(p.ink)),
            })
            .child(
                // Shorter than the track by the thumb, so the thumb stays on it.
                div()
                    .absolute()
                    .left_0()
                    .right(px(THUMB))
                    .top(px(1.))
                    .h(px(18.))
                    .child(div().absolute().left(relative(part)).w(px(THUMB)).h(px(18.)).rounded(px(5.)).bg(p.panel).border_2().border_color(p.ink)),
            )
            .child(drag_area(sub("track"), CursorStyle::PointingHand, {
                let (start, change) = (start.clone(), change.clone());
                move |d, window, cx| {
                    if d.first {
                        start(window, cx);
                    }
                    let thumb = THUMB / d.area.width.as_f32();
                    let part = ((d.at.x - thumb / 2.) / (1. - thumb)).clamp(0., 1.) as f64;
                    change(tidy(min + part * (max - min)), window, cx);
                }
            }));
        let changed = reset.is_some_and(|r| (r - value).abs() > 1e-9);
        let name = div()
            .id(sub("name"))
            .relative()
            .flex_none()
            .w(px(88.))
            .whitespace_nowrap()
            .tooltip(tip("横にドラッグで調整、Shiftで細かく、ダブルクリックで元の値"))
            .when(changed, |el| el.underline().text_decoration_2().text_decoration_color(p.accent))
            .when_some(reset, |el, reset| {
                let (start, change) = (start.clone(), change.clone());
                el.on_click(move |e, window, cx| {
                    if e.click_count() == 2 {
                        start(window, cx);
                        change(reset, window, cx);
                    }
                })
            })
            .child(label)
            .child(drag_area(sub("scrub"), CursorStyle::ResizeLeftRight, move |d, window, cx| {
                if d.first {
                    start(window, cx);
                    return typing.update(cx, |t, _| t.scrub = value);
                }
                let speed = if d.fine { 1600. } else { 220. };
                let to = typing.update(cx, |t, _| {
                    t.scrub = (t.scrub + f64::from(d.moved.x.as_f32() / speed) * (max - min)).clamp(min, max);
                    t.scrub
                });
                change(tidy(to), window, cx);
            }));
        let number = div().w(px(48.)).px(px(3.)).rounded(px(4.)).text_color(p.ink).hover(|s| s.bg(p.field)).child(input);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .min_h(look.d(26.))
            .child(name)
            .child(bar)
            .child(div().flex().flex_none().w(px(68.)).justify_end().text_color(p.muted).child(number).child(unit))
    }
}

const THUMB: f32 = 14.;

/// A button that opens a list to choose one thing from.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    name: SharedString,
    options: Vec<SharedString>,
    at: usize,
    width: Pixels,
    change: Rc<dyn Fn(usize, &mut Window, &mut App)>,
}

pub fn select(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    options: Vec<SharedString>,
    at: usize,
    width: Pixels,
    change: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Select {
    Select { id: id.into(), name: name.into(), options, at, width, change: Rc::new(change) }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = look(cx);
        let p = look.p;
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| None::<ScrollHandle>);
        let shown = open.read(cx).clone();
        let at = self.at;
        let label = self.options.get(at).cloned().unwrap_or_default();
        let toggle = open.clone();
        clickable(self.id.clone(), cx)
            .role(Role::ComboBox)
            .aria_label(self.name)
            .aria_value(label.clone())
            .aria_expanded(shown.is_some())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .w(self.width)
            .px(look.d(10.))
            .py(look.d(5.))
            .border_1()
            .border_color(p.line)
            .rounded(look.radius())
            .bg(p.field)
            .on_click(move |_, _, cx| {
                toggle.update(cx, |open, cx| {
                    *open = open.is_none().then(|| {
                        let scroll = ScrollHandle::new();
                        scroll.scroll_to_item(at);
                        scroll
                    });
                    cx.notify();
                })
            })
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(div().flex_none().text_color(p.muted).text_size(look.em(0.7)).child("▼"))
            .when_some(shown, |el, scroll| {
                let close = |open: &Entity<Option<ScrollHandle>>, cx: &mut App| {
                    open.update(cx, |open, cx| {
                        *open = None;
                        cx.notify();
                    });
                };
                let (out, escape) = (open.clone(), open.clone());
                let options = self.options.into_iter().enumerate().map(|(i, option)| {
                    let (change, open) = (self.change.clone(), open.clone());
                    div()
                        .id(i)
                        .role(Role::ListBoxOption)
                        .aria_label(option.clone())
                        .flex_none()
                        .px_2()
                        .py(px(3.))
                        .rounded(px(4.))
                        .truncate()
                        .cursor_pointer()
                        .map(|el| if i == at { el.bg(p.accent).text_color(p.accent_ink) } else { el.hover(|s| s.bg(p.field)) })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            close(&open, cx);
                            change(i, window, cx);
                        })
                        .child(option)
                });
                let list = div()
                    .id((self.id, "list"))
                    .occlude()
                    .w(self.width)
                    .max_h(px(320.))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .p_1()
                    .rounded(look.radius())
                    .bg(p.panel)
                    .border_1()
                    .border_color(p.line)
                    .shadow_lg()
                    .on_mouse_down_out(move |_, _, cx| close(&out, cx))
                    .children(options);
                el.on_key_down(move |e, _, cx| {
                    if e.keystroke.key == "escape" {
                        cx.stop_propagation();
                        close(&escape, cx);
                    }
                })
                .child(
                    div()
                        .absolute()
                        .left(px(-1.))
                        .top(relative(1.))
                        .child(deferred(anchored().anchor(Anchor::TopLeft).snap_to_window_with_margin(px(8.)).child(list)).with_priority(1)),
                )
            })
    }
}

/// Fills the rest of a flex container and scrolls its content.
#[derive(IntoElement)]
pub struct Scroll {
    id: ElementId,
    sideways: bool,
    content: AnyElement,
}

pub fn scroll(id: impl Into<ElementId>, content: impl IntoElement) -> Scroll {
    Scroll { id: id.into(), sideways: false, content: content.into_any_element() }
}

impl Scroll {
    pub fn sideways(mut self) -> Self {
        self.sideways = true;
        self
    }
}

impl RenderOnce for Scroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let thumb = look(cx).tint(0.22);
        let sideways = self.sideways;
        let handle = window.use_keyed_state((self.id.clone(), "at"), cx, |_, _| ScrollHandle::new()).read(cx).clone();
        let shown = handle.clone();
        let view = window.current_view();
        let along = move |p: Point<Pixels>| if sideways { p.x } else { p.y };
        let bar = canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let more = along(shown.max_offset());
                if more < px(1.) {
                    return;
                }
                let room = along(point(bounds.size.width, bounds.size.height));
                let length = (room * (room / (room + more))).max(px(24.));
                let start = (room - length) * (-along(shown.offset()) / more).clamp(0., 1.);
                let mut bar = bounds;
                if sideways {
                    bar.origin += point(start, px(3.));
                    bar.size = size(length, px(4.));
                } else {
                    bar.origin += point(px(3.), start);
                    bar.size = size(px(4.), length);
                }
                window.paint_quad(fill(bar, thumb).corner_radii(px(2.)));
            },
        );
        let drag = drag_area((self.id.clone(), "bar"), CursorStyle::Arrow, move |d, _, cx| {
            let more = along(handle.max_offset());
            let room = along(point(d.area.width, d.area.height));
            if more < px(1.) {
                return;
            }
            let to = (along(handle.offset()) - along(d.moved) * ((room + more) / room)).clamp(-more, px(0.));
            handle.set_offset(if sideways { point(to, px(0.)) } else { point(px(0.), to) });
            cx.notify(view);
        });
        let handle = window.use_keyed_state((self.id.clone(), "at"), cx, |_, _| ScrollHandle::new()).read(cx).clone();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                div()
                    .id(self.id)
                    .absolute()
                    .inset_0()
                    .map(|el| if sideways { el.overflow_x_scroll() } else { el.overflow_y_scroll() })
                    .track_scroll(&handle)
                    .child(self.content),
            )
            .child(
                div()
                    .absolute()
                    .map(|el| if sideways { el.bottom_0().left_0().right_0().h(px(10.)) } else { el.right_0().top_0().bottom_0().w(px(10.)) })
                    .child(bar.size_full())
                    .child(drag),
            )
    }
}
