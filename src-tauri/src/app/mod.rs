mod meter;
mod tray;

pub fn run() {
    tauri::Builder::default()
        // Registered first so a second launch exits before doing anything else.
        // The running instance has no window to focus yet.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            tray::create(app.handle())?;
            meter::start()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start Kinetik");
}
