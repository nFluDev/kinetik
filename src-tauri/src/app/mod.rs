mod meter;
mod settings;
mod status_item;
mod title;
mod tray;

use tauri::Manager;

use settings::Settings;

pub fn run() {
    tauri::Builder::default()
        // Registered first so a second launch exits before doing anything else.
        // The running instance has no window to focus yet.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let path = app.path().app_config_dir()?.join("settings.json");
            let settings = Settings::load(&path);
            // The meter starts first so the menu can talk to it. Its drawing
            // is queued on the main thread, so it runs after the tray exists.
            let handle = app.handle().clone();
            let meter = meter::start(settings.mode, move |display| {
                let app = handle.clone();
                if let Err(error) = handle.run_on_main_thread(move || tray::show(&app, display)) {
                    eprintln!("kinetik: {error}");
                }
            })?;
            tray::create(app.handle(), settings, path, meter)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start Kinetik");
}
