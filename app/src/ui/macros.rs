//! Editing the keyboard's macros.
use super::{
    input::{Input, InputEvent},
    look::look,
    widgets::{button, clickable, field, heading, note, row, scroll, select, stack},
};
use crate::{
    keyboard::{Keyboard, Listen},
    keycodes::{BASIC, describe},
    system::Physical,
};
use gpui::{Context, Entity, SharedString, Subscription, Window, div, prelude::*, px};
use std::sync::LazyLock;
use zoom75::macros::{Macro, Step};

static KEYS: LazyLock<Vec<SharedString>> =
    LazyLock::new(|| BASIC.iter().map(|k| if k.cap == k.name { k.cap.clone().into() } else { format!("{}（{}）", k.cap, k.name).into() }).collect());

pub struct Macros {
    kb: Entity<Keyboard>,
    at: usize,
    /// A field for each step that has one, and the steps they were made for.
    fields: Vec<Option<(Entity<Input>, Subscription)>>,
    made_for: Option<(usize, Macro)>,
    _watch: [Subscription; 2],
}

fn title(step: &Step) -> &'static str {
    match step {
        Step::Text { .. } => "文字を入力",
        Step::Tap { .. } => "キーを打つ",
        Step::Down { .. } => "押したままにする",
        Step::Up { .. } => "離す",
        Step::Delay { .. } => "待つ",
    }
}

fn summary(steps: &[Step]) -> String {
    let parts: Vec<String> = steps
        .iter()
        .filter_map(|s| match s {
            Step::Text { text } => Some(text.clone()),
            Step::Delay { ms } => Some(format!("{ms}ms")),
            Step::Up { .. } => None,
            Step::Tap { code } | Step::Down { code } => Some(describe((*code).into()).cap),
        })
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() { "空".into() } else { parts.join(" ") }
}

impl Macros {
    pub fn new(kb: Entity<Keyboard>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let watch = [cx.observe_in(&kb, window, |this, _, window, cx| this.refresh(window, cx)), cx.subscribe(&kb, |this, _, key: &Physical, cx| this.record(*key, cx))];
        let mut this = Self { kb, at: 0, fields: vec![], made_for: None, _watch: watch };
        this.refresh(window, cx);
        this
    }

    /// Makes the fields again when the steps changed in some other way than by typing in them.
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let steps = self.kb.read(cx).macros.get(self.at).cloned().unwrap_or_default();
        if self.made_for.as_ref().is_some_and(|(at, made)| *at == self.at && *made == steps) {
            return;
        }
        self.fields = steps
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let (text, hint) = match step {
                    Step::Text { text } => (text.clone(), "半角英数字"),
                    Step::Delay { ms } => (ms.to_string(), ""),
                    _ => return None,
                };
                let input = cx.new(|cx| Input::new(text, hint, window, cx));
                let typed = cx.subscribe_in(&input, window, move |this, input, e: &InputEvent, window, cx| this.typed(i, input, e, window, cx));
                Some((input, typed))
            })
            .collect();
        self.made_for = Some((self.at, steps));
    }

    fn typed(&mut self, i: usize, input: &Entity<Input>, e: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        let typed = input.read(cx).text().clone();
        let Some((at, made)) = &mut self.made_for else { return };
        match (made.get_mut(i), e) {
            (Some(Step::Text { text }), InputEvent::Change) => *text = typed.into(),
            (Some(Step::Delay { ms }), InputEvent::Submit | InputEvent::Blur) => {
                if let Ok(v) = typed.trim().parse::<u32>() {
                    *ms = v.clamp(1, 60000);
                }
                let ms = ms.to_string();
                input.update(cx, |input, cx| input.set_text(ms, window, cx));
            }
            _ => return,
        }
        let (at, steps) = (*at, made.clone());
        self.kb.update(cx, |kb, cx| {
            if let Some(m) = kb.macros.get_mut(at).filter(|m| **m != steps) {
                *m = steps;
                cx.notify();
            }
        });
    }

    fn edit(&mut self, change: impl FnOnce(&mut Macro), cx: &mut Context<Self>) {
        let at = self.at;
        self.kb.update(cx, |kb, cx| {
            if let Some(steps) = kb.macros.get_mut(at) {
                change(steps);
                cx.notify();
            }
        });
    }

    fn record(&mut self, key: Physical, cx: &mut Context<Self>) {
        let code = key.code;
        self.edit(
            |steps| match steps.last_mut() {
                Some(last) if !key.down && *last == (Step::Down { code }) => *last = Step::Tap { code },
                _ => steps.push(if key.down { Step::Down { code } } else { Step::Up { code } }),
            },
            cx,
        );
    }

    fn step(&self, i: usize, step: &Step, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let input = self.fields.get(i).and_then(|f| f.as_ref()).map(|f| f.0.clone());
        let control = match (step, input) {
            (Step::Text { .. }, Some(input)) => field(&input, cx).flex_1().into_any_element(),
            (Step::Delay { .. }, Some(input)) => row(cx).child(field(&input, cx).w(px(90.))).child("ミリ秒").into_any_element(),
            (Step::Tap { code } | Step::Down { code } | Step::Up { code }, _) => {
                let this = cx.entity();
                let at = BASIC.iter().position(|k| k.code == u16::from(*code)).unwrap_or(0);
                select(("key", i), "キー", KEYS.clone(), at, px(240.), move |to, _, cx| {
                    let to = BASIC[to].code as u8;
                    this.update(cx, |this, cx| {
                        this.edit(
                            |steps| {
                                if let Some(Step::Tap { code } | Step::Down { code } | Step::Up { code }) = steps.get_mut(i) {
                                    *code = to;
                                }
                            },
                            cx,
                        )
                    });
                })
                .into_any_element()
            }
            _ => div().into_any_element(),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .py(px(4.))
            .pr_3()
            .border_b_1()
            .border_color(look.p.line)
            .child(div().w(look.em(1.6)).text_right().text_color(look.p.muted).child((i + 1).to_string()))
            .child(div().w(look.em(9.)).flex_none().font(look.font(500.)).child(title(step)))
            .child(control)
            .when(!matches!(step, Step::Text { .. }), |el| el.child(div().flex_1()))
            .child(button("↑").id(("up", i)).name("上へ").disabled(i == 0).on_click(cx.listener(move |this, _, _, cx| this.edit(|s| s.swap(i - 1, i), cx))))
            .child(button("✕").id(("remove", i)).name("削除").on_click(cx.listener(move |this, _, _, cx| this.edit(
                |s| {
                    s.remove(i);
                },
                cx,
            ))))
    }
}

impl Render for Macros {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let p = look.p;
        let kb = self.kb.read(cx);
        let at = self.at;
        let Some(steps) = kb.macros.get(at).cloned() else {
            return div().p_6().child(note("キーボードをつなぐと、ここでマクロを編集できます。", cx));
        };
        let recording = kb.listen == Listen::Record;
        let list: Vec<_> = kb
            .macros
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let on = i == at;
                clickable(i, cx)
                    .aria_label(format!("マクロ {}", i + 1))
                    .aria_selected(on)
                    .flex()
                    .gap(px(10.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(look.radius())
                    .map(|el| if on { el.bg(p.accent).text_color(p.accent_ink) } else { el.hover(|s| s.bg(p.field)) })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.at = i;
                        this.kb.update(cx, |kb, cx| kb.listen(Listen::No, cx));
                        this.refresh(window, cx);
                    }))
                    .child(div().flex_none().w(look.em(2.4)).font(look.font(600.)).child(format!("M{}", i + 1)))
                    .child(div().flex_1().min_w_0().truncate().opacity(0.75).child(summary(m)))
            })
            .collect();
        let record = button(if recording { "録画を終える" } else { "キー操作を録画" }).id("record");
        let record = if recording { record.main() } else { record };
        let head = row(cx)
            .flex_none()
            .child(heading(format!("マクロ {}", at + 1), cx).flex_1())
            .child(record.on_click(cx.listener(move |this, _, _, cx| {
                this.kb.update(cx, |kb, cx| kb.listen(if recording { Listen::No } else { Listen::Record }, cx));
            })))
            .child(button("空にする").disabled(steps.is_empty()).on_click(cx.listener(|this, _, _, cx| this.edit(Vec::clear, cx))));
        let body = div().flex().flex_col().children(steps.iter().enumerate().map(|(i, s)| self.step(i, s, cx).into_any_element()).collect::<Vec<_>>()).when(steps.is_empty(), |el| {
            el.child(note(format!("まだ何もありません。録画するか、下から手順を足してください。キーに割り当てるには「配列」のマクロから M{} を選びます。", at + 1), cx))
        });
        let fresh = [
            Step::Text { text: String::new() },
            Step::Tap { code: 4 },
            Step::Down { code: 4 },
            Step::Up { code: 4 },
            Step::Delay { ms: 100 },
        ];
        let add = row(cx).flex_none().children(fresh.map(|step| {
            let name = format!("＋ {}", title(&step));
            button(name).on_click(cx.listener(move |this, _, _, cx| this.edit(|s| s.push(step.clone()), cx)))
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
                    .child(scroll("list", div().flex().flex_col().px(px(12.)).py(px(10.)).children(list))),
            )
            .child(stack(cx).flex_1().min_h_0().px(look.d(22.)).py(look.d(14.)).child(head).child(scroll(("steps", at), body)).child(add))
    }
}
