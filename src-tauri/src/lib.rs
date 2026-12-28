pub mod actions;
pub mod ai;
pub mod asr;
pub mod audio;
pub mod bridge;
pub mod capture;
pub mod card;
pub mod commands;
pub mod consent;
pub mod domain;
pub mod edit;
pub mod encode;
pub mod events;
pub mod export;
pub mod make;
pub mod objects;
pub mod platform;
pub mod ports;
pub mod process;
pub mod session;
pub mod settings;
pub mod shelf;
pub mod shell;
pub mod shoot;
pub mod sound;

static CLOSING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(session::record::recorder::Recorder::default())
        .manage(export::preview::PreviewSession::default())
        .manage(export::preview::look_stills::CardsSession::default())
        .manage(export::play::PlaySession::default())
        .manage(session::look::LookSession::default())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                use tauri::Manager;
                let recorder = window.state::<session::record::recorder::Recorder>();
                if recorder.is_busy() {
                    api.prevent_close();
                    if !CLOSING.swap(true, std::sync::atomic::Ordering::SeqCst) {
                        let app = window.app_handle().clone();
                        tauri::async_runtime::spawn(
                            session::record::close_guard::finish_and_close(app),
                        );
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_displays,
            commands::target_thumbnail,
            session::look::look_open,
            session::look::look_next,
            session::look::look_stop,
            commands::list_audio_inputs,
            session::record::recorder::start_recording,
            session::record::recorder::pause_recording,
            session::record::recorder::resume_recording,
            session::record::recorder_stop::stop_recording,
            session::record::switch_mic::switch_mic,
            session::record::switch_display::switch_display,
            commands::append_webcam,
            session::record::webcam_segments::mark_webcam_segment,
            commands::export_project,
            export::pipeline::run::cancel_export,
            commands::get_settings,
            commands::set_settings,
            edit::commands::get_edit,
            edit::commands::apply_edit_op,
            edit::commands::save_edit,
            edit::commands::click_zooms,
            edit::words::commands::free_text_area,
            edit::words::commands::free_text_try,
            edit::art::commands::graphic_try,
            edit::art::commands::graphic_area,
            edit::art::commands::graphic_icons,
            objects::commands::objects_find,
            objects::commands::objects_stop,
            objects::commands::objects_tidy,
            objects::commands::object_glimpse,
            objects::commands::objects_models,
            objects::commands::objects_fetch,
            objects::commands::objects_fetch_stop,
            objects::commands::objects_remove,
            shelf::commands::asset_list,
            shelf::commands::asset_photos,
            shelf::commands::asset_add,
            shelf::commands::asset_lay,
            shelf::commands::asset_dropped,
            shelf::commands::asset_keep,
            shelf::commands::asset_rename,
            shelf::commands::asset_remove,
            make::commands::make_status,
            make::commands::make_choose,
            make::commands::make_set_key,
            make::commands::make_fetch,
            make::commands::make_fetch_stop,
            make::commands::make_remove,
            make::commands::make_start,
            make::commands::make_stop,
            make::voice::commands::voice_list,
            make::voice::commands::voice_say,
            make::voice::commands::voice_stop,
            make::voice::commands::voice_sample,
            edit::made::commands::made_try,
            ai::commands::ai_propose,
            ai::commands::list_ollama_models,
            ai::director::desk::commands::director_status,
            ai::director::desk::commands::director_choose,
            ai::director::desk::commands::director_set_key,
            ai::director::desk::commands::director_run,
            ai::director::desk::commands::director_stop,
            ai::director::desk::commands::director_keep,
            ai::director::desk::commands::director_waiting,
            ai::director::desk::commands::director_drop_waiting,
            shoot::commands::demo_ready,
            shoot::commands::demo_plan,
            shoot::commands::demo_film,
            shoot::commands::demo_stop,
            shoot::commands::demo_open,
            shoot::commands::demo_close,
            consent::commands::asks_waiting,
            consent::commands::asks_answer,
            asr::commands::whisper_models,
            asr::commands::download_whisper_model,
            asr::commands::transcribe_project,
            export::preview::preview_frame,
            export::play::play_open,
            export::play::play_next,
            export::play::play_stop,
            export::preview::preview_bg,
            export::preview::look_stills::look_stills,
            export::preview::bg_thumbs::background_thumbs,
            export::preview::preview_track::camera_track,
            export::pipeline::silence::detect_silences,
            export::preview::preview_track::preview_layout,
            export::preview::preview_track::click_track,
            export::preview::preview_track::ensure_proxy,
            export::preview::preview_layouts::preview_layouts,
            export::preview::preview_fx::preview_fx_overlay,
            export::cursor::cursorpreview::cursor_sprites,
            export::cursor::cursorpreview::cursor_kinds,
            export::cursor::cursorpreview::cursor_layer,
            export::cursor::pack::list_cursor_packs,
            export::cursor::pack_import::import_cursor_pack,
            export::cursor::pack_template::create_pack_template,
            settings::bg_asset::import_background_asset,
            settings::bg_asset::background_asset_info,
            settings::bg_asset::remove_background_asset,
            export::preview::thumbs::ensure_thumbs,
            export::preview::thumbs::ensure_waveform,
            export::preview::peaks::audio_peaks,
            export::preview::thumbs::ensure_preview_audio,
            sound::film::commands::film_sounds,
            sound::film::commands::try_sound,
            export::preview::preprocess::preprocess_project,
            export::preview::preprocess::join_segments,
            commands::set_capturable,
            session::project::commands::open_project,
            session::project::commands::new_film,
            session::project::commands::list_recent_projects,
            session::project::recover::recover_takes,
            session::project::commands::get_launch_project,
            session::project::commands::get_project_manifest,
            session::project::commands::os_cursor_in_video,
        ])
        .setup(|app| {
            use tauri::Manager;
            let platform = std::sync::Arc::new(platform::current());
            app.manage(platform.clone());
            app.manage(session::project::commands::LaunchProject(
                session::project::commands::launch_project_from_argv(std::env::args()),
            ));
            let diag = crate::process::proc::init_ffmpeg(app.path().resource_dir().ok());
            let _ = std::fs::write(std::env::temp_dir().join("tcursor-ffmpeg.log"), diag);
            std::thread::spawn(crate::encode::ffmpeg_encoder::prewarm);
            std::thread::spawn(crate::export::preview::bg_thumbs::prewarm);
            if let Some(win) = app.get_webview_window("main") {
                if let Some(h) = crate::shell::window::handle(&win) {
                    let scale = win.scale_factor().unwrap_or(1.0);
                    shell::brand_icon::start(h, scale, platform.clone());
                }
                const CAPTURE_EXCLUDE: bool = true;
                if CAPTURE_EXCLUDE {
                    if let Some(h) = crate::shell::window::handle(&win) {
                        let ok = platform.system.exclude_from_capture(h, true);
                        if ok {
                            println!("capture exclusion applied");
                        } else {
                            eprintln!(
                                "WARNING: capture exclusion FAILED - HUD may appear in recordings"
                            );
                        }
                    }
                } else {
                    println!("capture exclusion DISABLED (dev) - HUD is screenshottable");
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
