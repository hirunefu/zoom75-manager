//! The keyboard's lighting.
use super::{
    look::look,
    widgets::{button, clickable, drag_area, note, row, scroll, slider, stack, strip},
};
use crate::{
    effects::{EFFECTS, reacts},
    keyboard::Keyboard,
};
use gpui::{BoxShadow, Context, CursorStyle, Entity, Hsla, Subscription, Window, black, div, hsla, linear_color_stop, linear_gradient, prelude::*, px, relative, white};
use zoom75::via::Rgb;

pub struct Light {
    kb: Entity<Keyboard>,
    _watch: Subscription,
}

const PERCENT: (f64, f64, f64) = (0., 100., 1.);

fn percent(v: u8) -> f64 {
    (f64::from(v) / 2.55).round()
}

/// `v` out of `most`, as a byte.
fn byte(v: f64, most: f64) -> u8 {
    (v / most * 255.).round() as u8
}

fn rainbow() -> Vec<Hsla> {
    (0..=6).map(|i| hsla(i as f32 / 6., 1., 0.5, 1.)).collect()
}

impl Light {
    pub fn new(kb: Entity<Keyboard>, cx: &mut Context<Self>) -> Self {
        Self { _watch: cx.observe(&kb, |_, _, cx| cx.notify()), kb }
    }

    fn change(&self, f: impl Fn(&mut Rgb, f64) + 'static) -> impl Fn(f64, &mut Window, &mut gpui::App) + 'static {
        let kb = self.kb.clone();
        move |v, _, cx| kb.update(cx, |kb, cx| kb.set_rgb(|rgb| f(rgb, v), cx))
    }
}

impl Render for Light {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let p = look.p;
        let kb = self.kb.read(cx);
        let Some(c) = kb.rgb else {
            return div().p_6().child(note("キーボードをつなぐと、ここでライトを調整できます。", cx));
        };
        let (changed, busy) = (kb.rgb_changed(), kb.busy);
        let effects = EFFECTS.iter().enumerate().map(|(i, name)| {
            let on = usize::from(c.effect) == i;
            clickable(i, cx)
                .aria_label(*name)
                .aria_selected(on)
                .min_w_0()
                .px(px(10.))
                .py(px(5.))
                .rounded(look.radius())
                .truncate()
                .map(|el| if on { el.bg(p.accent).text_color(p.accent_ink).font(look.font(600.)) } else { el.hover(|s| s.bg(p.field)) })
                .on_click(cx.listener(move |this, _, _, cx| this.kb.update(cx, |kb, cx| kb.set_rgb(|rgb| rgb.effect = i as u8, cx))))
                .child(*name)
        });
        let hue = f32::from(c.hue) / 255.;
        let part = f32::from(c.saturation) / 255.;
        let pad = div()
            .relative()
            .flex_1()
            .min_w(px(200.))
            .child(div().absolute().inset_0().child(strip(&rainbow(), look.radius())))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(look.radius())
                    .bg(linear_gradient(0., linear_color_stop(white(), 0.), linear_color_stop(white().opacity(0.), 1.))),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(hue))
                    .top(relative(1. - part))
                    .ml(px(-13.))
                    .mt(px(-13.))
                    .size(px(26.))
                    .rounded(px(13.))
                    .border(px(3.))
                    .border_color(white())
                    .bg(hsla(hue, 1., 1. - part / 2., 1.))
                    .shadow(vec![
                        BoxShadow::new(px(0.), px(0.), black().opacity(0.4)).spread_radius(px(1.)),
                        BoxShadow::new(px(0.), px(2.), black().opacity(0.4)).blur_radius(px(4.)),
                    ]),
            )
            .child(drag_area("pad", CursorStyle::Crosshair, {
                let kb = self.kb.clone();
                move |d, _, cx| {
                    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
                    kb.update(cx, |kb, cx| {
                        kb.set_rgb(
                            |rgb| {
                                rgb.hue = byte(d.at.x);
                                rgb.saturation = byte(1. - d.at.y);
                            },
                            cx,
                        )
                    });
                }
            }));
        let about = if reacts(c.effect) { "キーを打つと光る効果です。" } else { "" };
        let sliders = stack(cx)
            .flex_1()
            .min_w(px(320.))
            .child(slider("明るさ", percent(c.brightness), PERCENT, self.change(|rgb, v| rgb.brightness = byte(v, 100.))).unit("%"))
            .child(slider("速さ", percent(c.speed), PERCENT, self.change(|rgb, v| rgb.speed = byte(v, 100.))).unit("%"))
            .child(
                slider("色相", (f64::from(c.hue) / 255. * 360.).round(), (0., 360., 1.), self.change(|rgb, v| rgb.hue = byte(v, 360.)))
                    .unit("°")
                    .track(rainbow()),
            )
            .child(
                slider("彩度", percent(c.saturation), PERCENT, self.change(|rgb, v| rgb.saturation = byte(v, 100.)))
                    .unit("%")
                    .track(vec![white(), hsla(hue, 1., 0.5, 1.)]),
            )
            .child(note(format!("{about}変更はすぐキーボードに表れます。保存しないと、電源を切ったときに元へ戻ります。"), cx))
            .child(
                row(cx)
                    .child(button("元に戻す").disabled(!changed).on_click(cx.listener(|this, _, _, cx| this.kb.update(cx, |kb, cx| kb.revert_rgb(cx)))))
                    .child(
                        button("キーボードに保存")
                            .main()
                            .disabled(!changed || busy)
                            .on_click(cx.listener(|this, _, _, cx| this.kb.update(cx, |kb, cx| kb.save_rgb(cx)))),
                    ),
            );
        div()
            .flex()
            .size_full()
            .gap(px(28.))
            .px(look.d(22.))
            .py(look.d(16.))
            .child(div().flex().flex_grow(1.).flex_basis(relative(0.18)).min_w_0().child(scroll("effects", div().grid().grid_cols(3).gap(px(2.)).pr_3().children(effects))))
            .child(pad)
            .child(sliders)
    }
}
