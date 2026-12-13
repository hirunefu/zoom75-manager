//! The keyboard as it is, plus key and macro edits not yet written to it. Lives as long as the window.
use crate::{
    core::{BOOTLOADER, Core, KeyChange, Reply},
    effects::Hit,
    keycodes::{IME_TOGGLE, TRANSPARENT, add_ime_macro, from_keyboard, to_keyboard},
    layout::{COVERED, KEYS, Key, Spot},
    sensors::Readings,
    store::Snapshot,
    system::{Physical, take_keys},
};
use futures::StreamExt;
use gpui::{AppContext, Context, EventEmitter, Task};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, PoisonError},
    time::{Duration, Instant},
};
use zoom75::{
    macros::Macro,
    via::{Layer, Rgb},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Connecting,
    Online,
    Offline,
}

/// Where the keys the person types go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listen {
    No,
    /// The next one is assigned to the selected key.
    Assign,
    /// They are reported as events, for a macro.
    Record,
}

impl EventEmitter<Physical> for Keyboard {}

impl Drop for Keyboard {
    fn drop(&mut self) {
        take_keys(false);
    }
}

#[derive(Clone)]
pub struct Notice {
    pub text: String,
    pub bad: bool,
    /// Tells a new notice from an old one with the same text.
    pub id: usize,
}

type Place = (u8, Spot);
struct Edit {
    place: Place,
    before: Option<u16>,
    after: Option<u16>,
}

pub struct Keyboard {
    core: Arc<Core>,
    pub link: Link,
    pub rgb: Option<Rgb>,
    pub macros: Vec<Macro>,
    pub layer: u8,
    pub selected: Option<Spot>,
    pub busy: bool,
    pub readings: Option<Readings>,
    pub notice: Option<Notice>,
    /// Keys held down now, as USB HID usages.
    pub down: BTreeSet<u8>,
    pub listen: Listen,
    /// Recent key presses, for the lighting preview.
    pub hits: Vec<Hit>,
    started: Instant,
    layers: Vec<Layer>,
    saved_rgb: Option<Rgb>,
    saved_macros: Vec<Macro>,
    edits: BTreeMap<(u8, u8, u8), u16>,
    undo: Vec<Vec<Edit>>,
    redo: Vec<Vec<Edit>>,
    notices: usize,
    notice_timer: Task<()>,
    rgb_timer: Task<()>,
    rgb_sending: bool,
    _watch: [Task<()>; 2],
}

fn id((layer, spot): Place) -> (u8, u8, u8) {
    (layer, spot.row, spot.col)
}

impl Keyboard {
    pub fn new(core: Arc<Core>, cx: &mut Context<Self>) -> Self {
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        *core.watcher.lock().unwrap_or_else(PoisonError::into_inner) = Some(tx);
        let readings = cx.spawn(async move |this, cx| {
            while let Some(r) = rx.next().await {
                let shown = this.update(cx, |this, cx| {
                    this.readings = Some(r);
                    cx.notify();
                });
                if shown.is_err() {
                    break;
                }
            }
        });
        // Follows the cable.
        let cable = cx.spawn(async move |this, cx| {
            loop {
                let Ok(load) = this.update(cx, |this, cx| this.check(cx)) else { break };
                load.await;
                cx.background_executor().timer(Duration::from_secs(3)).await;
            }
        });
        let draft = core.store.settings().draft;
        Self {
            core,
            link: Link::Connecting,
            rgb: None,
            macros: vec![],
            layer: 0,
            selected: None,
            busy: false,
            readings: None,
            notice: None,
            down: BTreeSet::new(),
            listen: Listen::No,
            hits: vec![],
            started: Instant::now(),
            layers: vec![],
            saved_rgb: None,
            saved_macros: vec![],
            edits: draft.into_iter().map(|(l, r, c, code)| ((l, r, c), code)).collect(),
            undo: vec![],
            redo: vec![],
            notices: 0,
            notice_timer: Task::ready(()),
            rgb_timer: Task::ready(()),
            rgb_sending: false,
            _watch: [readings, cable],
        }
    }

    fn check(&mut self, cx: &mut Context<Self>) -> Task<()> {
        if self.busy {
            return Task::ready(());
        }
        let core = self.core.clone();
        let online = self.link == Link::Online;
        let look = cx.background_spawn(async move { if online { core.ping().then_some(None) } else { core.snapshot().ok().map(Some) } });
        cx.spawn(async move |this, cx| {
            let seen = look.await;
            let _ = this.update(cx, |this, cx| {
                match seen {
                    Some(Some(s)) => this.take(s),
                    Some(None) => return,
                    None if this.link == Link::Offline => return,
                    None => this.link = Link::Offline,
                }
                cx.notify();
            });
        })
    }

    fn take(&mut self, s: Snapshot) {
        if !self.macros_changed() {
            self.macros = s.macros.clone();
        }
        self.saved_macros = s.macros;
        self.rgb = Some(s.rgb);
        self.saved_rgb = Some(s.rgb);
        self.layers = s.layers;
        self.drop_written();
        self.link = Link::Online;
    }

    pub fn say(&mut self, text: impl Into<String>, bad: bool, cx: &mut Context<Self>) {
        self.notices += 1;
        self.notice = Some(Notice { text: text.into(), bad, id: self.notices });
        let time = Duration::from_millis(if bad { 9000 } else { 3500 });
        self.notice_timer = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(time).await;
            let _ = this.update(cx, |this, cx| {
                this.notice = None;
                cx.notify();
            });
        });
        cx.notify();
    }

    /// Runs `work` in the background, then `then` with what it gave. A failure is shown instead.
    pub fn attempt<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(&Core) -> Reply<T> + Send + 'static,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        self.busy = true;
        cx.notify();
        let core = self.core.clone();
        let done = cx.background_spawn(async move { work(&core) });
        cx.spawn(async move |this, cx| {
            let done = done.await;
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                match done {
                    Ok(v) => then(this, v, cx),
                    Err(e) => this.say(e, true, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn change_count(&self) -> usize {
        self.edits.len()
    }

    pub fn macros_changed(&self) -> bool {
        self.macros != self.saved_macros
    }

    pub fn rgb_changed(&self) -> bool {
        self.rgb != self.saved_rgb
    }

    pub fn pending(&self) -> bool {
        !self.edits.is_empty() || self.macros_changed()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// What is on the keyboard now, without the edits.
    pub fn original(&self, layer: u8, spot: Spot) -> u16 {
        self.on_keyboard(layer, spot.row, spot.col).unwrap_or(0)
    }

    pub fn code(&self, layer: u8, spot: Spot) -> u16 {
        self.edits.get(&id((layer, spot))).copied().unwrap_or_else(|| self.original(layer, spot))
    }

    /// What the key does on the open layer, looking through transparent keys, and whether it comes from a layer below.
    pub fn effective(&self, spot: Spot) -> (u16, bool) {
        let from = (1..=self.layer).rev().find(|l| self.code(*l, spot) != TRANSPARENT).unwrap_or(0);
        (self.code(from, spot), from != self.layer)
    }

    pub fn edited(&self, spot: Spot) -> bool {
        self.edits.contains_key(&id((self.layer, spot)))
    }

    pub fn layer_edited(&self, layer: u8) -> bool {
        self.edits.keys().any(|k| k.0 == layer)
    }

    /// The clock of [`Self::hits`].
    pub fn seconds(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    pub fn hit(&mut self, key: &Key, cx: &mut Context<Self>) {
        let at = self.seconds();
        self.hits.retain(|h| at - h.at < 4.);
        self.hits.push(Hit { x: key.x + key.w / 2., y: key.y + 0.5, at });
        cx.notify();
    }

    pub fn is_down(&self, spot: Spot) -> bool {
        u8::try_from(self.code(0, spot)).is_ok_and(|code| self.down.contains(&code))
    }

    /// Follows a key the person pressed or let go.
    pub fn press(&mut self, key: Physical, cx: &mut Context<Self>) {
        let code = key.code;
        if !key.down {
            self.down.remove(&code);
        } else if self.down.insert(code) {
            for key in KEYS.iter() {
                if self.code(0, key.spot) == u16::from(code) {
                    self.hit(key, cx);
                }
            }
        }
        match (self.listen, self.selected) {
            (Listen::Assign, Some(spot)) if key.down => {
                self.listen(Listen::No, cx);
                self.assign(spot, code.into(), cx);
            }
            (Listen::Record, _) if !key.repeat => cx.emit(key),
            _ => {}
        }
        cx.notify();
    }

    /// Keys the person types go to `to`, and do nothing else in the app meanwhile.
    pub fn listen(&mut self, to: Listen, cx: &mut Context<Self>) {
        self.listen = to;
        take_keys(to != Listen::No);
        cx.notify();
    }

    /// Forgets held keys, whose release another window gets.
    pub fn let_go(&mut self, cx: &mut Context<Self>) {
        self.down.clear();
        self.listen(Listen::No, cx);
    }

    pub fn select(&mut self, spot: Option<Spot>, cx: &mut Context<Self>) {
        self.selected = spot;
        if spot.is_none() && self.listen == Listen::Assign {
            self.listen(Listen::No, cx);
        }
        cx.notify();
    }

    pub fn assign(&mut self, spot: Spot, code: u16, cx: &mut Context<Self>) {
        self.commit([((self.layer, spot), code)], cx);
    }

    /// Puts a saved keyboard's keys and macros in as edits, so nothing is written until the person says so.
    pub fn stage(&mut self, s: Snapshot, cx: &mut Context<Self>) {
        let spots: Vec<Spot> = KEYS.iter().map(|k| k.spot).chain(COVERED).collect();
        let macros = &s.macros;
        let keys: Vec<_> = (0u8..)
            .zip(&s.layers)
            .flat_map(|(l, layer)| spots.iter().map(move |s| ((l, *s), from_keyboard(layer[s.row as usize][s.col as usize], macros))))
            .filter(|(_, code)| *code != BOOTLOADER)
            .collect();
        self.commit(keys, cx);
        self.macros = s.macros;
        cx.notify();
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        let Some(step) = self.undo.pop() else { return };
        for e in &step {
            self.put(e.place, e.before);
        }
        self.redo.push(step);
        self.keep_draft(cx);
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        let Some(step) = self.redo.pop() else { return };
        for e in &step {
            self.put(e.place, e.after);
        }
        self.undo.push(step);
        self.keep_draft(cx);
    }

    pub fn discard(&mut self, cx: &mut Context<Self>) {
        let step: Vec<Edit> = std::mem::take(&mut self.edits)
            .into_iter()
            .map(|((layer, row, col), code)| Edit { place: (layer, Spot { row, col }), before: Some(code), after: None })
            .collect();
        if !step.is_empty() {
            self.undo.push(step);
            self.redo.clear();
            self.keep_draft(cx);
        }
        self.macros = self.saved_macros.clone();
        cx.notify();
    }

    pub fn write(&mut self, cx: &mut Context<Self>) {
        if self.busy || !self.pending() || self.link != Link::Online {
            return;
        }
        if self.edits.values().any(|code| *code == IME_TOGGLE) && to_keyboard(IME_TOGGLE, &self.macros).is_none() {
            let used: BTreeSet<u16> = self.layers.iter().flatten().flatten().chain(self.edits.values()).copied().collect();
            if !add_ime_macro(&mut self.macros, |code| used.contains(&code)) {
                return self.say("「半/全」には空のマクロが1つ必要です。使っていないマクロを空にしてください。", true, cx);
            }
        }
        // Macros go first, so that no key plays one that is not there yet.
        if self.macros_changed() { self.write_macros(cx) } else { self.write_keys(cx) }
    }

    fn write_keys(&mut self, cx: &mut Context<Self>) {
        // A key whose macro is gone again by now stays as an edit.
        let changes: Vec<KeyChange> = self
            .edits
            .iter()
            .filter_map(|(&(layer, row, col), &code)| Some(KeyChange { layer, row, col, code: to_keyboard(code, &self.saved_macros)? }))
            .collect();
        self.attempt(
            cx,
            move |core| core.write_keys(&changes),
            |this, layers, cx| {
                this.layers = layers;
                // Keys changed while the writing ran stay as edits.
                this.drop_written();
                this.undo.clear();
                this.redo.clear();
                this.keep_draft(cx);
                this.say("キーボードに書き込みました", false, cx);
            },
        );
    }

    fn write_macros(&mut self, cx: &mut Context<Self>) {
        let sent = self.macros.clone();
        self.attempt(
            cx,
            {
                let sent = sent.clone();
                move |core| core.write_macros(&sent)
            },
            move |this, got, cx| {
                if this.macros == sent {
                    this.macros = got.clone();
                }
                this.saved_macros = got;
                if this.edits.is_empty() {
                    this.say("キーボードに書き込みました", false, cx);
                } else {
                    this.write_keys(cx);
                }
            },
        );
    }

    /// Shows on the keyboard at once, at most 25 times a second.
    pub fn set_rgb(&mut self, change: impl FnOnce(&mut Rgb), cx: &mut Context<Self>) {
        let Some(rgb) = &mut self.rgb else { return };
        change(rgb);
        if !self.rgb_sending {
            self.send_rgb(cx);
        }
        cx.notify();
    }

    fn send_rgb(&mut self, cx: &mut Context<Self>) {
        let Some(sent) = self.rgb else { return };
        self.rgb_sending = true;
        let core = self.core.clone();
        let done = cx.background_spawn(async move { core.write_rgb(sent) });
        self.rgb_timer = cx.spawn(async move |this, cx| {
            let done = done.await;
            cx.background_executor().timer(Duration::from_millis(40)).await;
            let _ = this.update(cx, |this, cx| {
                this.rgb_sending = false;
                match done {
                    Err(e) => this.say(e, true, cx),
                    Ok(()) if this.rgb != Some(sent) => this.send_rgb(cx),
                    Ok(()) => {}
                }
            });
        });
    }

    pub fn revert_rgb(&mut self, cx: &mut Context<Self>) {
        if let Some(saved) = self.saved_rgb {
            self.set_rgb(|rgb| *rgb = saved, cx);
        }
    }

    pub fn save_rgb(&mut self, cx: &mut Context<Self>) {
        let Some(kept) = self.rgb else { return };
        // Sent again here, so what is saved is what the window shows even if a change is still on its way.
        self.attempt(
            cx,
            move |core| core.write_rgb(kept).and_then(|()| core.save_rgb()),
            move |this, (), cx| {
                this.saved_rgb = Some(kept);
                this.say("ライトの設定をキーボードに保存しました", false, cx);
            },
        );
    }

    fn commit(&mut self, list: impl IntoIterator<Item = (Place, u16)>, cx: &mut Context<Self>) {
        let mut step = vec![];
        for (place, code) in list {
            let before = self.edits.get(&id(place)).copied();
            let after = (Some(code) != self.on_keyboard(place.0, place.1.row, place.1.col)).then_some(code);
            if before != after {
                self.put(place, after);
                step.push(Edit { place, before, after });
            }
        }
        if !step.is_empty() {
            self.undo.push(step);
            self.redo.clear();
            self.keep_draft(cx);
        }
    }

    fn drop_written(&mut self) {
        let mut edits = std::mem::take(&mut self.edits);
        edits.retain(|(l, r, c), code| self.on_keyboard(*l, *r, *c) != Some(*code));
        self.edits = edits;
    }

    fn on_keyboard(&self, layer: u8, row: u8, col: u8) -> Option<u16> {
        let code = *self.layers.get(layer as usize)?.get(row as usize)?.get(col as usize)?;
        Some(from_keyboard(code, &self.saved_macros))
    }

    fn put(&mut self, place: Place, code: Option<u16>) {
        match code {
            Some(code) => self.edits.insert(id(place), code),
            None => self.edits.remove(&id(place)),
        };
    }

    fn keep_draft(&mut self, cx: &mut Context<Self>) {
        let draft = self.edits.iter().map(|(&(l, r, c), &code)| (l, r, c, code)).collect();
        if let Err(e) = self.core.store.update(|s| s.draft = draft) {
            self.say(format!("変更を控えておけません。（{e}）"), true, cx);
        }
        cx.notify();
    }
}
