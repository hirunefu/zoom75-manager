//! Choosing what a key does.
use super::{
    input::{Input, InputEvent},
    look::look,
    widgets::{button, clickable, field, heading, note, row, scroll, stack, switch, tip},
};
use crate::{
    keyboard::{Keyboard, Listen},
    keycodes::{Code, GROUPS, IME_TOGGLE, MOD_BITS, TRANSPARENT, combo, describe, inner, is_basic, layer_tap, mod_tap, search},
    layout::{KEYS, Spot},
};
use gpui::{App, BoxShadow, ClickEvent, Context, Entity, Subscription, Window, div, prelude::*, px};

pub struct Keys {
    kb: Entity<Keyboard>,
    query: Entity<Input>,
    group: usize,
    advance: bool,
    mods: u16,
    _watch: [Subscription; 2],
}

impl Keys {
    pub fn new(kb: Entity<Keyboard>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| Input::new("", "検索（例: 音量）", window, cx));
        let watch = [
            cx.observe(&kb, |_, _, cx| cx.notify()),
            cx.subscribe(&query, |this, _, e, cx| match e {
                InputEvent::Change => cx.notify(),
                InputEvent::Submit => {
                    if let Some(code) = this.found(cx).first() {
                        this.assign(code.code, cx);
                    }
                }
                InputEvent::Blur => {}
            }),
        ];
        Self { kb, query, group: 0, advance: false, mods: 0, _watch: watch }
    }

    fn searching(&self, cx: &Context<Self>) -> bool {
        !self.query.read(cx).text().trim().is_empty()
    }

    fn found(&self, cx: &Context<Self>) -> Vec<&'static Code> {
        if self.searching(cx) { search(self.query.read(cx).text()) } else { GROUPS[self.group].codes.iter().collect() }
    }

    fn assign(&mut self, code: u16, cx: &mut Context<Self>) {
        let advance = self.advance;
        self.kb.update(cx, |kb, cx| {
            let Some(at) = kb.selected else { return };
            kb.assign(at, code, cx);
            if let Some(next) = KEYS.iter().skip_while(|k| k.spot != at).nth(1).filter(|_| advance) {
                kb.select(Some(next.spot), cx);
            }
        });
    }

    fn side(&self, spot: Spot, cx: &mut Context<Self>) -> gpui::Div {
        let kb = self.kb.read(cx);
        let (code, was, layer, listening) = (kb.code(kb.layer, spot), kb.original(kb.layer, spot), kb.layer, kb.listen == Listen::Assign);
        let base = inner(code);
        let this = cx.entity();
        let to = |code: u16| {
            let this = this.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| this.update(cx, |this, cx| this.assign(code, cx))
        };
        let title = stack(cx)
            .gap_0()
            .child(heading(describe(code).name, cx))
            .when(was != code, |el| el.child(note(format!("いまのキーボードでは「{}」", describe(was).name), cx)));
        let listen = cx.listener(move |this, _, _, cx| {
            this.kb.update(cx, |kb, cx| kb.listen(if listening { Listen::No } else { Listen::Assign }, cx));
        });
        let quick = row(cx)
            .flex_wrap()
            .child(button(if listening { "キーを押してください" } else { "押して割り当て" }).id("listen").tight().grow().on(listening).on_click(listen))
            .when(layer > 0, |el| el.child(button("下のレイヤーと同じ").tight().grow().on_click(to(TRANSPARENT))))
            .child(button("何もしない").tight().grow().on_click(to(0)));
        let side = stack(cx).child(title).child(quick);
        if !is_basic(base) || base >= 0xE0 || code == IME_TOGGLE {
            return side;
        }
        let mods = self.mods;
        side.child(
            stack(cx)
                .gap(px(6.))
                .child(note("修飾キーと組み合わせる", cx))
                .child(row(cx).children(MOD_BITS.map(|(bit, name)| {
                    button(name).tight().grow().on(mods & bit != 0).on_click(cx.listener(move |this, _, _, cx| {
                        this.mods ^= bit;
                        cx.notify();
                    }))
                })))
                .child(
                    row(cx)
                        .child(button("同時に押す").tight().grow().disabled(mods == 0).on_click(to(combo(mods, base))))
                        .child(button("長押しのとき").tight().grow().disabled(mods == 0).on_click(to(mod_tap(mods, base)))),
                )
                .child(note("長押しでレイヤー", cx))
                .child(row(cx).children((1..=5u16).map(|l| button(l.to_string()).tight().grow().name(format!("長押しでレイヤー{l}")).on_click(to(layer_tap(l, base)))))),
        )
    }

    fn codes(&self, cx: &mut Context<Self>) -> gpui::Div {
        let look = look(cx);
        let p = look.p;
        let kb = self.kb.read(cx);
        let current = kb.selected.map(|s| kb.code(kb.layer, s));
        let searching = self.searching(cx);
        let found = self.found(cx);
        let named = searching || GROUPS[self.group].named;
        let empty = found.is_empty();
        let edge = |color| vec![BoxShadow::new(px(0.), px(-2.), color).inset()];
        let codes: Vec<_> = found
            .into_iter()
            .map(|k| {
                let on = current == Some(k.code);
                let (bg, ink, small) = if on { (p.accent, p.accent_ink, p.accent_ink) } else { (p.field, p.ink, p.muted) };
                let name = (named && k.cap != k.name).then(|| k.name.clone());
                let long = name.is_some();
                clickable(("code", k.code as usize), cx)
                    .aria_label(k.name.clone())
                    .tooltip(tip(k.name.clone()))
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .justify_center()
                    .when(!long, |el| el.items_center())
                    .min_w(px(46.))
                    .min_h(px(42.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(look.radius())
                    .bg(bg)
                    .text_color(ink)
                    .shadow(edge(look.tint(0.12)))
                    .map(|el| match current {
                        None => el.opacity(0.6).cursor_default(),
                        Some(_) => el.when(!on, |el| el.hover(|s| s.bg(look.field_tint(0.14)))).active(|s| s.top(px(2.))),
                    })
                    .on_click(cx.listener(|this, _, _, cx| this.assign(k.code, cx)))
                    .child(div().font(look.legend(600.)).child(if k.cap.is_empty() { "なし".to_owned() } else { k.cap.clone() }))
                    .children(name.map(|name| div().text_size(look.em(0.82)).text_color(small).child(name)))
            })
            .collect();
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .px(px(3.))
            .pt(px(3.))
            .pb(px(16.))
            .children(codes)
            .when(empty, |el| el.child(note(format!("「{}」に合うキーはありません。", self.query.read(cx).text()), cx)))
            .children(GROUPS[self.group].note.filter(|_| !searching).map(|text| note(text, cx).w_full().max_w_full().mt(px(6.))))
    }
}

impl Render for Keys {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let p = look.p;
        let searching = self.searching(cx);
        let side = match self.kb.read(cx).selected {
            Some(spot) => self.side(spot, cx),
            None => stack(cx)
                .child(heading("変えたいキーを選んでください", cx))
                .child(note("上のキーボードでキーをクリックし、右の一覧から新しい動作を選びます。書き込むまでキーボードは変わりません。", cx)),
        };
        let tabs = GROUPS.iter().enumerate().map(|(i, g)| {
            let on = !searching && i == self.group;
            clickable(g.title, cx)
                .px(px(7.))
                .py(px(4.))
                .whitespace_nowrap()
                .border_b_2()
                .map(|el| {
                    if on {
                        el.font(look.font(600.)).border_color(p.accent)
                    } else {
                        el.text_color(p.muted).border_color(gpui::transparent_black()).hover(|s| s.text_color(p.ink))
                    }
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.group = i;
                    this.query.update(cx, |q, cx| q.set_text("", window, cx));
                    cx.notify();
                }))
                .child(g.title)
        });
        let bar = row(cx)
            .flex_none()
            .flex_wrap()
            .child(field(&self.query, cx).flex_none().w(px(160.)))
            .child(div().flex().children(tabs))
            .child(div().flex_1())
            .child(switch("advance", "次のキーへ進む", self.advance, cx, {
                let this = cx.entity();
                move |on, _, cx| {
                    this.update(cx, |this, cx| {
                        this.advance = on;
                        cx.notify();
                    })
                }
            }));
        div()
            .flex()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .w(px(320.))
                    .border_r_1()
                    .border_color(p.line)
                    .child(scroll("side", side.px(look.d(22.)).py(look.d(16.)))),
            )
            .child(
                stack(cx)
                    .flex_1()
                    .min_h_0()
                    .px(look.d(22.))
                    .pt(look.d(14.))
                    .child(bar)
                    // A new list starts from its top.
                    .child(scroll(("codes", if searching { usize::MAX } else { self.group }), self.codes(cx))),
            )
    }
}
