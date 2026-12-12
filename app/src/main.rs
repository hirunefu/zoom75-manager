#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod core;
mod device;
mod effects;
mod feed;
mod gpu;
mod keyboard;
mod keycodes;
mod layout;
mod picture;
mod sensors;
mod store;
mod system;
mod theme;
mod ui;

use crate::core::Core;
use futures::StreamExt;
use futures::channel::mpsc::UnboundedSender;
use gpui::{App, QuitMode, WindowingRequest};
use std::{path::PathBuf, sync::Arc};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

/// What happens outside the window.
enum Ask {
    Open,
    Quit,
}

fn tray(to: UnboundedSender<Ask>) -> anyhow::Result<TrayIcon> {
    let (open, quit) = (MenuItem::new("開く", true, None), MenuItem::new("終了", true, None));
    let menu = Menu::with_items(&[&open, &quit])?;
    let quit = quit.id().clone();
    MenuEvent::set_event_handler(Some(Arc::new({
        let to = to.clone();
        move |e: MenuEvent| drop(to.unbounded_send(if e.id == quit { Ask::Quit } else { Ask::Open }))
    })));
    TrayIconEvent::set_event_handler(Some(move |e| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            let _ = to.unbounded_send(Ask::Open);
        }
    }));
    Ok(TrayIconBuilder::new()
        .with_tooltip("ZOOM75 Manager")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        // The icon that build.rs puts in the program.
        .with_icon(Icon::from_resource(1, None)?)
        .build()?)
}

fn main() -> anyhow::Result<()> {
    let simulated = std::env::var_os("ZOOM75_SIM").is_some();
    let (tx, mut asked) = futures::channel::mpsc::unbounded();
    // A simulated keyboard may run beside the real app.
    let second = {
        let tx = tx.clone();
        move || drop(tx.unbounded_send(Ask::Open))
    };
    if !simulated && !system::only_copy(second) {
        return Ok(());
    }
    let data = PathBuf::from(std::env::var_os("APPDATA").ok_or_else(|| anyhow::anyhow!("APPDATA is not set"))?).join("local.zoom75.manager");
    let core = Arc::new(Core::open(if simulated { data.join("sim") } else { data }, simulated)?);
    feed::spawn(core.clone());

    // Without a window the app holds no GPU memory; ui::show connects to the GPU.
    gpui_platform::application().with_quit_mode(QuitMode::Explicit).with_windowing(WindowingRequest::Headless).run(move |cx: &mut App| {
        let icon = tray(tx).map_err(|e| eprintln!("tray: {e}")).ok();
        ui::init(core, cx);
        // Without a tray icon a hidden app could not be reached.
        if icon.is_none() || !std::env::args().any(|a| a == system::HIDDEN) {
            ui::show(cx);
        }
        cx.spawn(async move |cx| {
            let _icon = icon;
            while let Some(ask) = asked.next().await {
                cx.update(|cx| match ask {
                    Ask::Open => ui::show(cx),
                    Ask::Quit => cx.quit(),
                });
            }
        })
        .detach();
    });
    Ok(())
}
