mod appupdate;
mod commands;
mod config;
mod error;
mod game;
mod gistsync;
mod health;
mod install;
mod localmod;
mod logs;
mod migrate;
mod models;
mod paths;
mod profiles;
mod publish;
mod release;
mod resolver;
mod server;
mod settings;
mod share;
mod sync;
mod thunderstore;
mod transfer;
mod util;

use commands::AppCtx;
use std::path::PathBuf;
use std::sync::{Mutex, RwLock};
use std::time::Duration;
use tauri::Manager;

/// Portable mode: a file or folder named `portable` next to the executable moves all data to `<exe dir>/data`.
fn portable_root() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    dir.join("portable").exists().then(|| dir.join("data"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be first: a second instance (e.g. a `valheim-mod-manager://` link) hands its arguments to this one.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        // Remember window size, position and maximized state across restarts.
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            let portable = portable_root();
            let root = match &portable {
                Some(p) => p.clone(),
                None => app.path().app_data_dir()?,
            };
            // `tauri.dev.conf.json` switches the identifier, which already moves the data dir: the dev app
            // never shares profiles with the installed one.
            let dev = app.config().identifier.ends_with(".dev");
            let paths = paths::Paths::new(root);
            paths.ensure()?;
            let client = thunderstore::http_client(Duration::from_secs(15), Duration::from_secs(60))?;
            app.manage(AppCtx {
                settings: RwLock::new(settings::load(&paths)),
                detected: RwLock::new(game::detect()),
                index: thunderstore::IndexStore::new(),
                sync: sync::SyncHandle::default(),
                client,
                log_tail: Mutex::new(None),
                gist_cache: Default::default(),
                pending_update: Mutex::new(None),
                portable: portable.is_some(),
                dev,
                paths,
            });
            if dev {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.set_title("Valheim Mod Manager [DEV]");
                }
            }
            tauri::async_runtime::spawn(commands::index_worker(app.handle().clone()));
            // The installers register the scheme; this covers `npm run tauri dev` and the portable build. The
            // dev app registers its own scheme (`valheim-mod-manager-dev`, tauri.dev.conf.json), so a test
            // companion's button opens the dev app and never the installed one.
            #[cfg(any(windows, target_os = "linux"))]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                if let Err(e) = app.deep_link().register_all() {
                    eprintln!("deep link registration failed: {e}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::get_index,
            commands::refresh_index,
            commands::get_package,
            commands::get_package_doc,
            commands::thunderstore_categories,
            commands::modpack_preview,
            commands::publish_modpack,
            commands::get_package_wiki,
            commands::get_wiki_page,
            commands::create_profile,
            commands::delete_profile,
            commands::activate_profile,
            commands::rename_profile,
            commands::clone_profile,
            commands::set_mods,
            commands::set_mod_enabled,
            commands::repair_profile,
            commands::add_local_mods,
            commands::import_profile_code,
            commands::import_profile_file,
            commands::import_profile_url,
            commands::set_server_link,
            commands::check_server,
            commands::check_all_servers,
            commands::discover_server,
            commands::adopt_server,
            commands::transfer_plan,
            commands::transfer_run,
            commands::set_profile_override,
            commands::restore_snapshot,
            commands::publish_profile,
            commands::publish_gist,
            commands::invite_link,
            commands::apply_release,
            commands::discard_release,
            commands::list_foreign_profiles,
            commands::import_foreign_profile,
            commands::export_profile_code,
            commands::export_profile_file,
            commands::launch_game,
            commands::get_settings,
            commands::save_settings,
            commands::check_app_update,
            commands::install_app_update,
            commands::detect_game,
            commands::clear_download_cache,
            commands::open_folder,
            commands::list_config_files,
            commands::get_config_file,
            commands::save_config_file,
            commands::start_log_tail,
            commands::stop_log_tail,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
