#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod commands;
mod device;
mod feed;
mod sensors;
mod store;

use tauri::{
    AppHandle, Manager, RunEvent, WebviewWindowBuilder,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

/// Passed by Windows at sign-in: start in the tray without a window.
const HIDDEN: &str = "--hidden";

fn show(app: &AppHandle) {
    let opened = match app.get_webview_window("main") {
        Some(w) => Ok(w),
        None => WebviewWindowBuilder::from_config(app, &app.config().app.windows[0]).and_then(|b| b.build()),
    };
    match opened {
        Ok(w) => {
            let _ = w.unminimize();
            let _ = w.set_focus();
        }
        Err(e) => eprintln!("window: {e}"),
    }
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", "開く", true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?,
        ],
    )?;
    let mut builder = TrayIconBuilder::new()
        .tooltip("ZOOM75 Manager")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "open" => show(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn main() {
    let simulated = std::env::var_os("ZOOM75_SIM").is_some();
    let mut builder = tauri::Builder::default();
    // A simulated keyboard may run beside the real app.
    if !simulated {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)));
    }
    builder
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec![HIDDEN])))
        .invoke_handler(tauri::generate_handler![
            commands::ping,
            commands::snapshot,
            commands::write_keys,
            commands::write_rgb,
            commands::save_rgb,
            commands::write_macros,
            commands::profiles,
            commands::profile_save,
            commands::profile_load,
            commands::profile_delete,
            commands::open_data_folder,
            commands::feed,
            commands::set_feed,
            commands::ui_prefs,
            commands::set_ui_prefs,
            commands::autostart,
            commands::set_autostart,
            commands::send_picture,
            commands::restore_picture,
        ])
        .setup(move |app| {
            let mut dir = app.path().app_data_dir()?;
            if simulated {
                dir.push("sim");
            }
            let store = store::Store::open(dir)?;
            app.manage(device::Device::new(simulated));
            app.manage(feed::Feed::new(store.settings().feed));
            app.manage(store);
            app.manage(commands::Transfer(Default::default()));
            tray(app.handle())?;
            feed::spawn(app.handle().clone());
            if !std::env::args().any(|a| a == HIDDEN) {
                show(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("start the app")
        .run(|_, event| {
            // Closing the window frees the webview; the tray icon keeps the process.
            if let RunEvent::ExitRequested { api, code: None, .. } = event {
                api.prevent_exit();
            }
        });
}
