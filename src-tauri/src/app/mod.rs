mod controller;
mod meter;
mod mini;
mod pages;
mod placement;
mod settings;
mod status_item;
mod title;
mod tray;
mod updater;
mod view;

use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use controller::Controller;
use settings::Settings;

pub fn run() {
    let builder = tauri::Builder::default();
    // Launching (for example at login) must not take focus from other apps.
    #[cfg(target_os = "macos")]
    let builder = builder.activate_ignoring_other_apps(false);
    builder
        // Registered first so a second launch exits before doing anything else.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            controller::reopen(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            controller::mini_ready,
            controller::mini_close,
            controller::mini_minimize,
            controller::mini_toggle_pin,
            controller::mini_cycle_unit,
            controller::mini_drag,
            pages::page_state,
            pages::page_change,
            pages::page_close,
            pages::open_input_monitoring,
            pages::reopen_app,
            updater::update_state,
            updater::update_install,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let path = app.path().app_config_dir()?.join("settings.json");
            let settings = Settings::load(&path);
            // The meter starts first so the menu can talk to it. Its drawing
            // is queued on the main thread, so it runs after this setup.
            let handle = app.handle().clone();
            let meter = meter::start(settings.mode, move |display| {
                let app = handle.clone();
                controller::report(
                    handle.run_on_main_thread(move || controller::display(&app, display)),
                );
            })?;
            let items = tray::create(app.handle(), &settings)?;
            let saved = settings.mini_x.zip(settings.mini_y);
            app.manage(Controller::new(settings, path, meter, items));
            app.manage(updater::Updates::default());
            app.set_menu(tray::app_menu(app.handle())?)?;
            mini::create(app.handle(), saved)?;
            controller::apply_saved(app.handle());
            updater::start(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to start Kinetik")
        .run(|app, event| match event {
            // A Dock icon click, or opening the app while it runs.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => controller::reopen(app),
            RunEvent::WindowEvent {
                label,
                event: WindowEvent::Destroyed,
                ..
            } if pages::is_page(&label) => controller::refresh_dock_icon(app, Some(&label)),
            _ => {}
        });
}
