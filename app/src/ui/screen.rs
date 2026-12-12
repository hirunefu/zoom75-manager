//! What the keyboard's screen shows: this PC's values, or a picture.
use super::{
    look::look,
    picture::Picture,
    widgets::{button, heading, note, row, scroll, select, stack, switch},
};
use crate::{
    core::Core,
    feed::{FeedConfig, Source},
    keyboard::Keyboard,
    sensors::Readings,
    system,
};
use gpui::{AnyElement, Context, Entity, SharedString, Subscription, Window, div, prelude::*, px};
use std::sync::Arc;

const SOURCES: [(Source, &str, &str); 6] = [
    (Source::Off, "送らない", ""),
    (Source::CpuLoad, "CPU使用率", "%"),
    (Source::CpuTemp, "CPU温度", "℃"),
    (Source::GpuTemp, "GPU温度", "℃"),
    (Source::GpuLoad, "GPU使用率", "%"),
    (Source::MemLoad, "メモリ使用率", "%"),
];

pub struct Screen {
    kb: Entity<Keyboard>,
    config: FeedConfig,
    autostart: bool,
    picture: Option<Entity<Picture>>,
    _watch: Subscription,
}

impl Screen {
    pub fn new(core: Arc<Core>, kb: Entity<Keyboard>, cx: &mut Context<Self>) -> Self {
        Self { _watch: cx.observe(&kb, |_, _, cx| cx.notify()), kb, config: core.feed.get(), autostart: system::autostart(), picture: None }
    }

    fn change(&mut self, f: impl FnOnce(&mut FeedConfig), cx: &mut Context<Self>) {
        f(&mut self.config);
        let config = self.config;
        self.kb.update(cx, |kb, cx| kb.attempt(cx, move |core| core.set_feed(config), |_, (), _| {}));
        cx.notify();
    }

    fn set_autostart(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Err(e) = system::set_autostart(on) {
            self.kb.update(cx, |kb, cx| kb.say(e, true, cx));
        }
        self.autostart = system::autostart();
        cx.notify();
    }

    fn source(&self, name: &'static str, now: Source, cx: &mut Context<Self>, set: fn(&mut FeedConfig, Source)) -> AnyElement {
        let this = cx.entity();
        let at = SOURCES.iter().position(|s| s.0 == now).unwrap_or(0);
        select(name, name, SOURCES.iter().map(|s| s.1.into()).collect(), at, px(190.), move |i, _, cx| {
            this.update(cx, |this, cx| this.change(|c| set(c, SOURCES[i].0), cx));
        })
        .into_any_element()
    }

    fn toggle(&self, label: &'static str, on: bool, cx: &mut Context<Self>, set: fn(&mut FeedConfig, bool)) -> AnyElement {
        let this = cx.entity();
        switch(label, label, on, cx, move |on, _, cx| this.update(cx, |this, cx| this.change(|c| set(c, on), cx))).into_any_element()
    }

    fn feed(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let line = look.p.line;
        let c = self.config;
        let seen = self.kb.read(cx).readings.clone();
        let r = seen.clone().unwrap_or_default();
        let shown = |text: Option<String>| SharedString::from(text.unwrap_or_else(|| "取得できません".into()));
        let value = |source: Source| match (source, SOURCES.iter().find(|s| s.0 == source)) {
            (Source::Off, _) | (_, None) => SharedString::default(),
            (_, Some((_, _, unit))) => shown(source.value(&r).map(|v| format!("{v}{unit}"))),
        };
        let rows = [
            ("CPU温度の欄", self.source("CPU温度の欄", c.cpu, cx, |c, s| c.cpu = s), value(c.cpu)),
            ("GPU温度の欄", self.source("GPU温度の欄", c.gpu, cx, |c, s| c.gpu = s), value(c.gpu)),
            ("ファンの欄", self.toggle("GPUファンの回転数", c.fan, cx, |c, on| c.fan = on), shown(r.gpu_fan.map(|v| format!("{v} rpm")))),
            ("通信速度の欄", self.toggle("上りと下りの合計", c.net, cx, |c, on| c.net = on), shown(r.net.map(|v| format!("{:.1} Mbps", f64::from(v) / 100.)))),
            ("時計", self.toggle("PCの時刻に合わせる", c.clock, cx, |c, on| c.clock = on), SharedString::default()),
        ];
        let cells = |a: AnyElement, b: AnyElement, c: AnyElement| {
            div()
                .flex()
                .items_center()
                .border_b_1()
                .border_color(line)
                .py(look.d(4.))
                .child(div().w(px(150.)).child(a))
                .child(div().w(px(230.)).child(b))
                .child(div().w(px(180.)).child(c))
        };
        let title = |text: &'static str| div().text_color(look.p.muted).child(text).into_any_element();
        let table = div().flex().flex_col().flex_none().child(cells(title("ディスプレイの欄"), title("送る値"), title("いまの値"))).children(rows.map(|(name, control, value)| {
            let value = div().font(look.font(600.)).child(value).into_any_element();
            cells(name.into_any_element(), control, value).min_h(look.d(38.))
        }));
        let no_sensor = c.cpu == Source::CpuTemp && seen.is_some_and(|r: Readings| r.cpu_temp.is_none());
        let this = cx.entity();
        div()
            .flex()
            .gap(px(56.))
            .px(look.d(26.))
            .py(look.d(10.))
            .child(
                stack(cx)
                    .flex_1()
                    .min_w(px(260.))
                    .child(heading("PCの情報をディスプレイに映す", cx))
                    .child(
                        div()
                            .font(look.font(600.))
                            .text_size(look.em(1.15))
                            .child(self.toggle(if c.enabled { "2秒ごとに送っています" } else { "止まっています" }, c.enabled, cx, |c, on| c.enabled = on)),
                    )
                    .child(note("ウィンドウを閉じても、タスクトレイに残って送り続けます。止めるにはこのスイッチを切るか、トレイのアイコンから終了します。", cx))
                    .child(div().flex().child(switch("autostart", "Windowsの起動時に始める", self.autostart, cx, move |on, _, cx| {
                        this.update(cx, |this, cx| this.set_autostart(on, cx))
                    }))),
            )
            .child(stack(cx).flex_grow(1.).child(table).when(no_sensor, |el| {
                el.child(note(
                    "CPU温度を読むには、LibreHardwareMonitorを起動し、Options の Remote Web Server を有効にしてください。なければCPU使用率を選べます。",
                    cx,
                ))
            }))
    }
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = look(cx);
        let kb = self.kb.clone();
        let tabs = row(cx)
            .flex_none()
            .px(look.d(26.))
            .pt(look.d(12.))
            .child(button("PCの情報").on(self.picture.is_none()).on_click(cx.listener(|this, _, _, cx| {
                this.picture = None;
                cx.notify();
            })))
            .child(button("画像とGIF").on(self.picture.is_some()).on_click(cx.listener(move |this, _, _, cx| {
                if this.picture.is_none() {
                    this.picture = Some(cx.new(|cx| Picture::new(kb.clone(), cx)));
                }
                cx.notify();
            })));
        div().flex().flex_col().size_full().child(tabs).map(|el| match &self.picture {
            Some(picture) => el.child(div().flex_1().min_h_0().px(look.d(30.)).py(px(18.)).child(picture.clone())),
            None => el.child(scroll("feed", self.feed(cx))),
        })
    }
}
