//! Changing how the app looks.
use super::{
    input::{Input, InputEvent},
    look::{look, restyle, theme},
    widgets::{Slider, button, clickable, field, heading, note, row, scroll, slider, stack, tip},
};
use crate::{
    keyboard::Keyboard,
    theme::{COLORWAYS, Color, Colorway, MONO, Place, SANS, Tokens, color, contrast},
};
use gpui::{
    AnimationExt, App, Bounds, ClipboardItem, Context, Div, ElementId, Entity, MouseButton, PathBuilder, Pixels, SpringAnimation, SpringConfig, SpringState, Subscription,
    Window, canvas, div, point, prelude::*, px, rgb,
};

type Part<T> = (fn(&Tokens) -> T, fn(&mut Tokens, T));

/// A color the person can change. `on` is what it is printed on.
struct Swatch {
    title: &'static str,
    part: Part<Color>,
    on: Option<fn(&Tokens) -> Color>,
}

macro_rules! part {
    ($name:ident) => {
        (|t| t.$name, |t, v| t.$name = v)
    };
}

const SWATCHES: [Swatch; 8] = [
    Swatch { title: "背景", part: part!(desk), on: None },
    Swatch { title: "ケース", part: part!(case), on: None },
    Swatch { title: "文字キー", part: part!(alpha), on: None },
    Swatch { title: "文字キーの印字", part: part!(alpha_ink), on: Some(|t| t.alpha) },
    Swatch { title: "修飾キー", part: part!(modifier), on: None },
    Swatch { title: "修飾キーの印字", part: part!(mod_ink), on: Some(|t| t.modifier) },
    Swatch { title: "差し色", part: part!(accent), on: None },
    Swatch { title: "差し色の印字", part: part!(accent_ink), on: Some(|t| t.accent) },
];

/// A number the person can change: its label, range with step, and unit.
type Dial = (&'static str, (f64, f64, f64), &'static str, Part<f64>);

const CAP: [Dial; 7] = [
    ("すき間", (0., 12., 0.5), "px", part!(gap)),
    ("角の丸み", (0., 20., 0.5), "px", part!(radius)),
    ("側面の厚み", (0., 16., 0.5), "px", part!(skirt)),
    ("くぼみ", (0., 1.5, 0.01), "", part!(dish)),
    ("影の濃さ", (0., 1., 0.01), "", part!(shadow)),
    ("光の向き", (90., 270., 1.), "°", part!(light)),
    ("枠の太さ", (4., 48., 1.), "px", part!(bezel)),
];
const LEGEND: [Dial; 2] = [("大きさ", (8., 26., 0.5), "", part!(legend_size)), ("太さ", (100., 900., 100.), "", part!(legend_weight))];
const UI: [Dial; 4] = [
    ("文字の大きさ", (11., 17., 0.5), "px", part!(ui_size)),
    ("角の丸み", (0., 16., 1.), "px", part!(ui_radius)),
    ("余白", (0.7, 1.4, 0.05), "", part!(density)),
    ("補足文字の濃さ", (0.6, 1., 0.01), "", part!(contrast)),
];
const MOTION: [Dial; 5] = [
    ("ばねの硬さ", (80., 1200., 10.), "", part!(stiffness)),
    ("揺れの収まり", (6., 80., 1.), "", part!(damping)),
    ("重さ", (0.3, 4., 0.1), "", part!(mass)),
    ("沈む深さ", (0., 10., 0.5), "px", part!(travel)),
    ("波の遅れ", (0., 30., 1.), "ms", part!(stagger)),
];
/// Offered for both fonts, besides any other installed font the person names.
const FONTS: [(&str, &str); 6] = [
    ("Gen Interface", SANS),
    ("Martian Mono", MONO),
    ("Segoe UI", "Segoe UI Variable Display"),
    ("Bahnschrift", "Bahnschrift"),
    ("Cascadia", "Cascadia Code"),
    ("BIZ UDP", "BIZ UDPGothic"),
];

pub struct Studio {
    kb: Entity<Keyboard>,
    picked: usize,
    name: Entity<Input>,
    legend_font: Entity<Input>,
    ui_font: Entity<Input>,
    json: Entity<Input>,
    ball: bool,
    _watch: [Subscription; 4],
}

fn mark(_: &mut Window, cx: &mut App) {
    restyle(cx, |theme| theme.mark());
}

fn dials(dials: &'static [Dial], group: &'static str, cx: &App) -> Vec<Slider> {
    let theme = theme(cx);
    dials
        .iter()
        .map(|(label, range, unit, (get, set))| {
            slider(label, get(&theme.t), *range, move |v, _, cx| restyle(cx, |theme| set(&mut theme.t, v)))
                .id(ElementId::from((group.into(), *label)))
                .unit(unit)
                .reset(get(theme.base()))
                .on_start(mark)
        })
        .collect()
}

impl Studio {
    pub fn new(kb: Entity<Keyboard>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let t = theme(cx).t.clone();
        let name = cx.new(|cx| Input::new("", "名前を付けて残す", window, cx).limit(30));
        let legend_font = cx.new(|cx| Input::new(t.legend_font, SANS, window, cx));
        let ui_font = cx.new(|cx| Input::new(t.ui_font, SANS, window, cx));
        let json = cx.new(|cx| Input::new("", "ここにJSONを貼り付けて読み込む", window, cx));
        let font = |set: fn(&mut Tokens, String)| {
            move |_: &mut Self, input: &Entity<Input>, e: &InputEvent, _: &mut Window, cx: &mut Context<Self>| {
                if matches!(e, InputEvent::Submit | InputEvent::Blur) {
                    let family = input.read(cx).text().trim().to_owned();
                    put_font(if family.is_empty() { SANS.into() } else { family }, set, cx);
                }
            }
        };
        let watch = [
            cx.subscribe_in(&name, window, |this, _, e, window, cx| match e {
                InputEvent::Change => cx.notify(),
                InputEvent::Submit => this.keep(window, cx),
                InputEvent::Blur => {}
            }),
            cx.subscribe_in(&legend_font, window, font(|t, f| t.legend_font = f)),
            cx.subscribe_in(&ui_font, window, font(|t, f| t.ui_font = f)),
            cx.subscribe_in(&json, window, |this, input, e, window, cx| {
                let text = input.read(cx).text().clone();
                if !matches!(e, InputEvent::Change) || text.trim().is_empty() {
                    return;
                }
                input.update(cx, |input, cx| input.set_text("", window, cx));
                this.paste(&text, cx);
            }),
        ];
        Self { kb, picked: 6, name, legend_font, ui_font, json, ball: false, _watch: watch }
    }

    fn paste(&mut self, text: &str, cx: &mut Context<Self>) {
        let mut ok = false;
        restyle(cx, |theme| {
            let mut t = theme.t.clone();
            ok = t.paste(text);
            if ok {
                theme.mark();
                theme.t = t;
            }
        });
        let said = if ok { "テーマを読み込みました" } else { "テーマのJSONとして読めませんでした" };
        self.kb.update(cx, |kb, cx| kb.say(said, !ok, cx));
    }

    fn nameable(&self, cx: &App) -> Option<String> {
        let name = self.name.read(cx).text().trim().to_owned();
        (!name.is_empty() && COLORWAYS.iter().all(|c| c.name != name)).then_some(name)
    }

    fn keep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(name) = self.nameable(cx) {
            restyle(cx, |theme| theme.keep(name));
            self.name.update(cx, |input, cx| input.set_text("", window, cx));
        }
    }

    fn way(&self, i: usize, way: &Colorway, own: bool, cx: &mut Context<Self>) -> Div {
        let look = look(cx);
        let p = look.p;
        let on = theme(cx).name == way.name;
        let t = &way.tokens;
        let chips = [t.case, t.alpha, t.modifier, t.accent].map(|c| div().w(px(14.)).h(px(20.)).bg(color(c, 1.)));
        let (wear, drop) = (way.clone(), way.name.clone());
        row(cx)
            .flex_none()
            .child(
                clickable(("way", i), cx)
                    .aria_label(way.name.clone())
                    .aria_selected(on)
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(look.d(8.))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(look.radius())
                    .border_2()
                    .font(look.font(500.))
                    .map(|el| if on { el.bg(p.field).border_color(p.accent) } else { el.border_color(gpui::transparent_black()).hover(|s| s.bg(p.field)) })
                    .on_click(cx.listener(move |_, _, _, cx| restyle(cx, |theme| theme.wear(&wear))))
                    .child(div().flex().flex_none().border_1().border_color(p.line).children(chips))
                    .child(div().truncate().child(way.name.clone())),
            )
            .when(own, |el| {
                let label = format!("{drop}を削除");
                el.child(button("✕").id(("drop", i)).name(label).on_click(move |_, _, cx| restyle(cx, |theme| theme.discard(&drop))))
            })
    }

    fn ways(&self, cx: &mut Context<Self>) -> Div {
        let theme = theme(cx);
        let changed = theme.changed();
        let ways: Vec<(Colorway, bool)> = COLORWAYS.iter().map(|c| (c.clone(), false)).chain(theme.mine.iter().map(|c| (c.clone(), true))).collect();
        let compare = |on: bool| move |_: &mut Window, cx: &mut App| restyle(cx, move |theme| theme.comparing = on && theme.changed());
        section(cx)
            .child(heading("配色", cx))
            .children(ways.iter().enumerate().map(|(i, (way, own))| self.way(i, way, *own, cx)).collect::<Vec<_>>())
            .child(
                row(cx)
                    .flex_none()
                    .child(field(&self.name, cx).flex_1())
                    .child(button("残す").disabled(self.nameable(cx).is_none()).on_click(cx.listener(|this, _, window, cx| this.keep(window, cx)))),
            )
            .child(
                div()
                    .id("compare")
                    .flex_none()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| compare(true)(window, cx))
                    .on_mouse_up(MouseButton::Left, move |_, window, cx| compare(false)(window, cx))
                    .on_mouse_up_out(MouseButton::Left, move |_, window, cx| compare(false)(window, cx))
                    .child(button("押している間だけ元と比べる").disabled(!changed).on_click(|_, _, _| {})),
            )
    }

    fn colors(&self, cx: &mut Context<Self>) -> Div {
        let look = look(cx);
        let p = look.p;
        let theme = theme(cx);
        let (t, base) = (&theme.t, theme.base());
        let (get, set) = SWATCHES[self.picked].part;
        let (now, was) = (get(t), get(base));
        let swatches = SWATCHES.iter().enumerate().map(|(i, s)| {
            let on = i == self.picked;
            let ratio = s.on.map(|on| contrast(s.part.0(t), on(t)));
            clickable(s.title, cx)
                .aria_label(s.title)
                .aria_selected(on)
                .flex()
                .min_w_0()
                .items_center()
                .gap(px(6.))
                .px(px(4.))
                .py(px(2.))
                .rounded(look.radius())
                .border_2()
                .border_color(if on { p.accent } else { gpui::transparent_black() })
                .text_size(look.em(0.9))
                .whitespace_nowrap()
                .hover(|s| s.bg(p.field))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.picked = i;
                    cx.notify();
                }))
                .child(div().flex_none().size(px(18.)).rounded(px(5.)).border_1().border_color(p.line).bg(color(s.part.0(t), 1.)))
                .child(div().flex_1().child(s.title))
                .children(ratio.map(|ratio| {
                    div()
                        .id("ratio")
                        .text_size(look.em(0.8))
                        .tooltip(tip("文字と地のコントラスト比。4.5以上が読みやすさの目安"))
                        .when(ratio < 4.5, |el| el.underline().text_decoration_wavy().text_decoration_color(rgb(0xd0342c)))
                        .child(format!("{ratio:.1}"))
                }))
        });
        let channels = [("明るさ", (0., 1., 0.005), "", 8), ("鮮やかさ", (0., 0.32, 0.002), "", 4), ("色相", (0., 360., 1.), "°", 12)];
        let sliders = channels.into_iter().enumerate().map(|(channel, (label, range, unit, stops))| {
            let track = (0..=stops)
                .map(|i| {
                    let mut c = now;
                    c[channel] = range.1 * f64::from(i) / f64::from(stops);
                    color(c, 1.)
                })
                .collect();
            let change = move |v: f64, _: &mut Window, cx: &mut App| {
                restyle(cx, |theme| {
                    let mut c = get(&theme.t);
                    c[channel] = v;
                    set(&mut theme.t, c);
                })
            };
            slider(label, now[channel], range, change).id(ElementId::from(("channel".into(), label))).unit(unit).reset(was[channel]).track(track).on_start(mark)
        });
        section(cx).child(heading("色", cx)).child(div().flex_none().grid().grid_cols(2).gap(px(2.)).children(swatches)).children(sliders)
    }

    /// A font name to type, over names to choose from.
    fn font(&self, input: &Entity<Input>, now: &str, set: fn(&mut Tokens, String), cx: &mut Context<Self>) -> Div {
        let installed = cx.text_system().all_font_names();
        let choices = FONTS.into_iter().filter(|(_, family)| installed.iter().any(|have| have == family));
        let chips: Vec<_> = choices
            .map(|(label, family)| {
                let input = input.clone();
                button(label).id(ElementId::from((("font", input.entity_id()).into(), family))).name(family).tight().on(now == family).on_click(
                    move |_, window, cx| {
                        input.update(cx, |input, cx| input.set_text(family, window, cx));
                        put_font(family.into(), set, cx);
                    },
                )
            })
            .collect();
        stack(cx).flex_none().gap(px(6.)).child(field(input, cx)).child(div().flex().flex_wrap().gap(px(4.)).text_size(look(cx).em(0.85)).children(chips))
    }

    fn text(&self, cx: &mut Context<Self>) -> Div {
        let t = theme(cx).t.clone();
        let place = [(Place::Corner, "左上"), (Place::Center, "中央")].map(|(place, title)| {
            button(title).grow().on(t.legend_place == place).on_click(move |_, _, cx| {
                restyle(cx, |theme| {
                    theme.mark();
                    theme.t.legend_place = place;
                })
            })
        });
        section(cx)
            .child(heading("印字", cx))
            .child(self.font(&self.legend_font, &t.legend_font, |t, f| t.legend_font = f, cx))
            .children(dials(&LEGEND, "legend", cx))
            .child(row(cx).flex_none().children(place))
            .child(heading("画面の文字", cx).mt(px(10.)))
            .child(self.font(&self.ui_font, &t.ui_font, |t, f| t.ui_font = f, cx))
            .children(dials(&UI, "ui", cx))
    }

    fn motion(&self, cx: &mut Context<Self>) -> Div {
        let look = look(cx);
        let p = look.p;
        let spring = look.t.spring();
        let time = spring.settle_time(SpringState::default(), 1., 0.005);
        let seconds = time.as_secs_f32().min(2.);
        let curve = canvas(
            |_, _, _| {},
            move |area, (), window, _| {
                let y = |part: f32| area.bottom() - area.size.height * 0.68 * part - px(6.);
                window.paint_quad(gpui::fill(Bounds::new(point(area.left(), y(1.)), gpui::size(area.size.width, px(1.))), p.line));
                let mut path = PathBuilder::stroke(px(2.));
                let mut state = SpringState::default();
                path.move_to(point(area.left(), y(0.)));
                for i in 1..=60 {
                    state = spring.step(state, 1., seconds / 60.);
                    path.line_to(point(area.left() + area.size.width * (i as f32 / 60.), y(state.position)));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, p.ink);
                }
            },
        );
        let ball = div().absolute().top_0().size(px(14.)).rounded(px(7.)).bg(p.accent);
        let trial = clickable("trial", cx)
            .aria_label("動きを試す")
            .relative()
            .flex_none()
            .h(px(92.))
            .rounded(look.radius())
            .bg(p.field)
            .on_click(cx.listener(|this, _, _, cx| {
                this.ball = !this.ball;
                cx.notify();
            }))
            .child(div().absolute().top_0().left_0().right_0().h(px(66.)).overflow_hidden().child(curve.size_full()))
            .child(div().absolute().left(px(10.)).bottom(px(21.)).child(moving(ball, spring, if self.ball { 110. } else { 0. })))
            .child(
                div()
                    .absolute()
                    .right(px(10.))
                    .bottom(px(3.))
                    .text_size(look.em(0.85))
                    .text_color(p.muted)
                    .child(format!("{}ms　クリックで試す", time.as_millis().min(9999))),
            );
        section(cx).child(heading("動き", cx)).child(trial).children(dials(&MOTION, "motion", cx))
    }

    fn share(&self, cx: &mut Context<Self>) -> Div {
        section(cx)
            .child(heading("テーマを渡す", cx))
            .child(note("いまの見た目をJSONとしてコピーし、ほかのPCに貼り付けられます。", cx))
            .child(div().flex().flex_none().child(button("JSONをコピー").on_click(cx.listener(|this, _, _, cx| {
                let text = serde_json::to_string_pretty(&theme(cx).t).unwrap_or_default();
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                this.kb.update(cx, |kb, cx| kb.say("テーマのJSONをコピーしました", false, cx));
            }))))
            .child(field(&self.json, cx))
    }
}

fn put_font(family: String, set: fn(&mut Tokens, String), cx: &mut App) {
    let mut to = theme(cx).t.clone();
    set(&mut to, family);
    if to != theme(cx).t {
        restyle(cx, |theme| {
            theme.mark();
            theme.t = to;
        });
    }
}

fn moving(ball: Div, spring: SpringConfig, to: f32) -> impl IntoElement {
    ball.with_spring("ball", SpringAnimation::new(spring).to(to), |el, at| el.left(px(at)))
}

fn section(cx: &App) -> Div {
    let look = look(cx);
    div().flex().flex_col().gap(look.d(7.)).px(look.d(18.)).py(look.d(14.))
}

impl Render for Studio {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = look(cx).p.line;
        let column = |id: &'static str, width: Pixels, content: Div| {
            div().flex().flex_none().h_full().w(width).border_r_1().border_color(line).child(scroll(id, content))
        };
        let columns = div()
            .flex()
            .h_full()
            .child(column("ways", px(250.), self.ways(cx)))
            .child(column("colors", px(310.), self.colors(cx)))
            .child(column("cap", px(300.), section(cx).child(heading("キーキャップ", cx)).children(dials(&CAP, "cap", cx))))
            .child(column("text", px(300.), self.text(cx)))
            .child(column("motion", px(300.), self.motion(cx)))
            .child(column("share", px(300.), self.share(cx)));
        div().flex().size_full().child(scroll("studio", columns).sideways())
    }
}
