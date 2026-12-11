// Verhindert unter Windows ein zusätzliches Konsolenfenster im Release-Build.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, RunEvent, WindowEvent};
use verwaltung_app::tauri_commands::{
    appointments, catalog, close_session, data, diagnose, entities, session, AppState,
};

fn main() {
    // Für das Protokoll-Ziel der Frühwarnung; wird in `setup` gesetzt.
    let handle_cell = std::sync::Arc::new(std::sync::OnceLock::new());
    let handle_for_setup = handle_cell.clone();
    let builder = tauri::Builder::default();
    // Ein zweiter Start (Doppelklick) holt das offene Fenster nach vorn, statt ein zweites
    // Programm zu starten (zwei Programme würden sich Sperre und Protokoll teilen).
    let multi = std::env::var(verwaltung_app::startup::ENV_MULTI).ok();
    let builder = if verwaltung_app::startup::single_instance(cfg!(debug_assertions), multi) {
        builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
    } else {
        builder
    };
    let app = builder
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                        file_name: None,
                    }),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Dispatch(
                        diagnose::log_target(handle_cell),
                    )),
                ])
                .level(log::LevelFilter::Info)
                // Ortszeit, damit Protokoll und Bericht dieselben Uhrzeiten zeigen.
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .max_file_size(1_000_000)
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepOne)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            verwaltung_app::commands::diagnostics::install_panic_hook();
            log::info!("Programmstart, Version {}", env!("CARGO_PKG_VERSION"));
            verwaltung_app::commands::resources::start_peak_sampler();
            let _ = handle_for_setup.set(app.handle().clone());
            let config_dir = app.path().app_config_dir()?;
            app.manage(AppState::new(config_dir));
            diagnose::start_retry(app.handle());
            #[cfg(debug_assertions)]
            open_db_for_tests(app);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                close_session(&window.state::<AppState>());
            }
        })
        .invoke_handler(tauri::generate_handler![
            session::last_path,
            session::open_file,
            session::create_file,
            session::take_over,
            session::session_info,
            session::close_file,
            session::diagnostics_snapshot,
            session::diagnostics_log,
            session::save_report,
            session::self_test,
            diagnose::diagnose_settings,
            diagnose::set_diagnose_enabled,
            diagnose::diagnose_heartbeat_due,
            diagnose::diagnostics_publish,
            diagnose::diagnostics_write_folder,
            data::search_addresses,
            data::count_active_members,
            data::export_addresses,
            data::change_category,
            data::list_groups,
            data::save_group,
            data::load_group,
            data::delete_group,
            data::rename_group,
            data::filter_options,
            data::backup_overview,
            data::set_secondary_dir,
            data::backup_now,
            data::restore_backup,
            data::export_all,
            data::import_database_empty,
            data::import_preview,
            data::import_apply,
            data::persons_import_preview,
            data::persons_import_apply,
            data::import_undo,
            data::backup_if_changed,
            data::get_retention,
            data::set_retention,
            data::export_import_preview,
            data::export_report,
            data::group_recipients,
            data::group_open_count,
            data::set_group_recipients,
            data::list_duplicates,
            data::person_duplicates,
            data::dismiss_duplicate,
            data::merge_persons,
            entities::organisation_detail,
            entities::person_detail,
            entities::list_people,
            entities::list_organisations,
            entities::create_organisation,
            entities::update_organisation,
            entities::delete_organisation,
            entities::create_person,
            entities::update_person,
            entities::delete_person,
            entities::create_affiliation,
            entities::update_affiliation,
            entities::delete_affiliation,
            entities::create_membership,
            entities::update_membership,
            entities::delete_membership,
            entities::set_member_category,
            entities::assign_label,
            entities::unassign_label,
            entities::add_org_email,
            entities::update_org_email,
            entities::remove_org_email,
            entities::make_main_email,
            entities::email_labels,
            entities::mail_notes_candidates,
            entities::move_mails_from_notes,
            catalog::list_lookups,
            catalog::create_lookup,
            catalog::rename_lookup,
            catalog::delete_lookup,
            catalog::list_label_tree,
            catalog::create_label_group,
            catalog::create_label,
            catalog::rename_label,
            catalog::delete_label,
            catalog::delete_label_group,
            catalog::rename_label_group,
            catalog::list_teams,
            catalog::team_members,
            catalog::create_team,
            catalog::update_team,
            catalog::delete_team,
            catalog::add_team_member,
            catalog::remove_team_member,
            appointments::appointment_years,
            appointments::list_appointments,
            appointments::appointment_detail,
            appointments::appointment_group_names,
            appointments::export_attendance,
            appointments::create_appointment,
            appointments::update_appointment,
            appointments::delete_appointment,
            appointments::add_participants,
            appointments::remove_participant,
            appointments::set_participant_flag,
            appointments::set_participant_flag_all,
            appointments::add_check,
            appointments::rename_check,
            appointments::set_check_done,
            appointments::remove_check,
            appointments::preview_transfer,
            appointments::transfer_year,
            appointments::appointment_mail,
            appointments::person_appointment_count,
            appointments::person_appointments,
        ])
        .build(tauri::generate_context!())
        .expect("Programm konnte nicht gestartet werden");
    // Auch bei Cmd+Q, Abmelden oder Herunterfahren sauber schliessen.
    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            close_session(&handle.state::<AppState>());
            log::info!("Programmende");
        }
    });
}

/// Debug-Builds: Datei aus `MITGLIEDERVERWALTUNG_DB` öffnen (für E2E-Tests ohne Dateidialog).
#[cfg(debug_assertions)]
fn open_db_for_tests(app: &tauri::App) {
    use verwaltung_app::startup::{db_from_env, open_startup_db, ENV_VAR};
    if let Some(path) = db_from_env(std::env::var(ENV_VAR).ok()) {
        let who = verwaltung_app::identity::identity_from_env();
        if let Err(err) = open_startup_db(&app.state::<AppState>(), &path, &who) {
            eprintln!("Testdatei konnte nicht geöffnet werden: {err}");
        }
    }
}
