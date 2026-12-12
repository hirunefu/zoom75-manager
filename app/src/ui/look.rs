//! The theme as the window draws it.
use crate::{
    core::Core,
    theme::{Paint, Theme, Tokens, color, font, mix},
};
use gpui::{App, BorrowAppContext, Font, Global, Hsla, Pixels, Task, px};
use std::{sync::Arc, time::Duration};

#[derive(Clone)]
pub struct Look {
    pub t: Arc<Tokens>,
    pub p: Paint,
}

struct Wardrobe {
    theme: Theme,
    look: Look,
    core: Arc<Core>,
    saving: Task<()>,
}
impl Global for Wardrobe {}

pub fn init(core: Arc<Core>, cx: &mut App) {
    let theme = Theme::load(core.store.settings().ui);
    let look = Look::of(&theme);
    cx.set_global(Wardrobe { theme, look, core, saving: Task::ready(()) });
}

pub fn look(cx: &App) -> Look {
    cx.global::<Wardrobe>().look.clone()
}

pub fn theme(cx: &App) -> &Theme {
    &cx.global::<Wardrobe>().theme
}

/// Changes the theme, shows it, and saves it once the changes pause.
pub fn restyle(cx: &mut App, change: impl FnOnce(&mut Theme)) {
    cx.update_global::<Wardrobe, _>(|w, cx| {
        change(&mut w.theme);
        w.look = Look::of(&w.theme);
        let (core, ui) = (w.core.clone(), w.theme.saved());
        w.saving = cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_millis(300)).await;
            if let Err(e) = core.store.update(|s| s.ui = ui) {
                eprintln!("settings: {e}");
            }
        });
    });
    cx.refresh_windows();
}

impl Look {
    fn of(theme: &Theme) -> Self {
        let t = Arc::new(theme.shown().clone());
        Self { p: t.paint(), t }
    }

    /// A multiple of the text size.
    pub fn em(&self, n: f64) -> Pixels {
        px((self.t.ui_size * n) as f32)
    }

    /// A length that follows the density.
    pub fn d(&self, n: f64) -> Pixels {
        px((n * self.t.density) as f32)
    }

    pub fn radius(&self) -> Pixels {
        px(self.t.ui_radius as f32)
    }

    /// The text color, `part` strong.
    pub fn tint(&self, part: f64) -> Hsla {
        color(self.p.ink_base, part)
    }

    pub fn field_tint(&self, part: f64) -> Hsla {
        color(mix(self.p.ink_base, self.p.field_base, part), 1.)
    }

    pub fn font(&self, weight: f64) -> Font {
        font(&self.t.ui_font, weight)
    }

    pub fn legend(&self, weight: f64) -> Font {
        font(&self.t.legend_font, weight)
    }
}
