//! Keyboards saved on this PC.
use super::{
    input::{Input, InputEvent},
    look::look,
    widgets::{button, field, heading, note, row, scroll, stack},
};
use crate::{
    keyboard::{Keyboard, Link},
    store::ProfileEntry,
};
use gpui::{Context, Entity, Subscription, Window, div, prelude::*, px};

pub struct Profiles {
    kb: Entity<Keyboard>,
    list: Vec<ProfileEntry>,
    name: Entity<Input>,
    /// The one whose removal waits for a second click.
    asking: Option<String>,
    _watch: [Subscription; 2],
}

impl Profiles {
    pub fn new(kb: Entity<Keyboard>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| Input::new("", "名前（例: 仕事用）", window, cx).limit(40));
        let watch = [
            cx.observe(&kb, |_, _, cx| cx.notify()),
            cx.subscribe_in(&name, window, |this, _, e, window, cx| match e {
                InputEvent::Change => cx.notify(),
                InputEvent::Submit => this.save(window, cx),
                InputEvent::Blur => {}
            }),
        ];
        let this = Self { kb, list: vec![], name, asking: None, _watch: watch };
        this.refresh(cx);
        this
    }

    fn refresh(&self, cx: &mut Context<Self>) {
        let this = cx.weak_entity();
        self.kb.update(cx, |kb, cx| {
            kb.attempt(
                cx,
                |core| core.profiles(),
                move |_, list, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.list = list;
                        cx.notify();
                    });
                },
            )
        });
    }

    fn ready(&self, cx: &Context<Self>) -> bool {
        let kb = self.kb.read(cx);
        !self.name.read(cx).text().trim().is_empty() && !kb.busy && kb.link == Link::Online
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.ready(cx) {
            return;
        }
        let name = self.name.read(cx).text().trim().to_owned();
        self.name.update(cx, |input, cx| input.set_text("", window, cx));
        let this = cx.weak_entity();
        self.kb.update(cx, |kb, cx| {
            let saved = name.clone();
            kb.attempt(
                cx,
                move |core| core.profile_save(name),
                move |kb, (), cx| {
                    kb.say(format!("「{saved}」を保存しました"), false, cx);
                    // The keyboard is in use until this returns.
                    cx.defer(move |cx| drop(this.update(cx, |this, cx| this.refresh(cx))));
                },
            )
        });
    }

    fn open(&mut self, p: ProfileEntry, cx: &mut Context<Self>) {
        self.kb.update(cx, |kb, cx| {
            kb.attempt(
                cx,
                move |core| core.profile_load(&p.id, p.backup),
                |kb, s, cx| {
                    kb.stage(s, cx);
                    let what = if kb.pending() { "変更として読み込みました。確認して書き込んでください" } else { "キーとマクロは、いまのキーボードと同じです" };
                    kb.say(what, false, cx);
                },
            )
        });
    }

    fn remove(&mut self, p: ProfileEntry, cx: &mut Context<Self>) {
        self.asking = None;
        let this = cx.weak_entity();
        self.kb.update(cx, |kb, cx| {
            kb.attempt(
                cx,
                move |core| core.profile_delete(&p.id, p.backup),
                move |_, (), cx| cx.defer(move |cx| drop(this.update(cx, |this, cx| this.refresh(cx)))),
            )
        });
    }

    fn entry(&self, i: usize, p: &ProfileEntry, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let about = div()
            .flex_1()
            .min_w_0()
            .when(!p.backup, |el| el.child(div().truncate().font(look.font(600.)).child(p.name.clone())))
            .child(div().text_color(look.p.muted).child(p.saved_at.clone()));
        let line = div().flex().flex_none().items_center().gap(px(6.)).py(px(6.)).pr_3().border_b_1().border_color(look.p.line).child(about);
        let (a, b) = (p.clone(), p.clone());
        if self.asking.as_ref() == Some(&p.id) {
            line.child(button("本当に削除").id(("sure", i)).main().on_click(cx.listener(move |this, _, _, cx| this.remove(a.clone(), cx)))).child(
                button("やめる").id(("stop", i)).on_click(cx.listener(|this, _, _, cx| {
                    this.asking = None;
                    cx.notify();
                })),
            )
        } else {
            line.child(button("読み込む").id(("load", i)).on_click(cx.listener(move |this, _, _, cx| this.open(a.clone(), cx)))).child(
                button("削除").id(("remove", i)).on_click(cx.listener(move |this, _, _, cx| {
                    this.asking = Some(b.id.clone());
                    cx.notify();
                })),
            )
        }
    }
}

impl Render for Profiles {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let save = stack(cx)
            .flex_1()
            .child(heading("いまのキーボードを保存", cx))
            .child(
                row(cx)
                    .child(field(&self.name, cx).flex_1())
                    .child(button("保存").main().disabled(!self.ready(cx)).on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))),
            )
            .child(note("キー配列、マクロ、ライトの設定をこのPCに保存します。キーボードに書き込む前には、自動でバックアップも作ります。", cx))
            .child(div().flex().child(button("保存先のフォルダを開く").on_click(cx.listener(|this, _, _, cx| {
                this.kb.update(cx, |kb, cx| kb.attempt(cx, |core| core.open_data_folder(), |_, (), _| {}));
            }))));
        let lists = [("保存したもの", false), ("自動バックアップ", true)].map(|(title, backup)| {
            let mine: Vec<_> = self.list.iter().enumerate().filter(|(_, p)| p.backup == backup).collect();
            let empty = mine.is_empty();
            let entries: Vec<_> = mine.into_iter().map(|(i, p)| self.entry(i, p, cx).into_any_element()).collect();
            let entries = div().flex().flex_col().children(entries).when(empty, |el| el.child(note("まだありません。", cx)));
            stack(cx).flex_1().min_h_0().child(heading(title, cx)).child(scroll(title, entries))
        });
        div().flex().size_full().gap(px(40.)).px(look.d(26.)).py(look.d(18.)).child(save).children(lists)
    }
}
