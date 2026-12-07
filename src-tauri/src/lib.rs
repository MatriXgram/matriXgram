#![recursion_limit = "256"]
//! Tauri binder: transport and setup only.
//!
//! This crate is the thin frontend adapter. All domain logic lives in the
//! workspace library crates (`auth`, `rooms`, `chat`, `verification`,
//! `assets`, `storage`, `protocol`, `types`). The binder:
//!
//! - resolves `types::Paths` from the `AppHandle` during setup,
//! - initializes the app secret + encrypted database,
//! - clears the disk-backed media cache on startup,
//! - registers an `EventSink` that wraps `AppHandle::emit`,
//! - starts the room-update worker and the verification-state watcher (via the
//!   `AuthState::on_client_ready` hook),
//! - exposes `#[tauri::command]` adapters in `commands.rs` that delegate to the
//!   library crates.

use std::sync::Arc;

use tauri::Manager;
#[cfg(desktop)]
use tauri::WindowEvent;

#[cfg(desktop)]
mod background;
mod commands;
mod webview_media;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|_app, _argv, _cwd| {
            // Deep-link events are emitted by the plugin for forwarded launches.
        }));
    }

    builder
        .setup(|app| {
            let deep_link_registered = {
                #[cfg(any(windows, target_os = "linux"))]
                {
                    use tauri_plugin_deep_link::DeepLinkExt;

                    match app.deep_link().register_all() {
                        Ok(()) => true,
                        Err(error) => {
                            log::warn!("Skipping deep-link runtime registration: {error}");
                            false
                        }
                    }
                }

                #[cfg(not(any(windows, target_os = "linux")))]
                {
                    true
                }
            };

            let handle = app.handle().clone();
            let paths = commands::resolve_paths(&handle)?;
            #[cfg(desktop)]
            let background_mode = background::BackgroundModeState::load(
                paths.data_file("background-mode.json"),
                &handle,
            )
            .map_err(std::io::Error::other)?;
            assets::initialize_media_cache_dir(paths.cache_dir());
            if let Ok(limit) = std::fs::read_to_string(paths.data_file("media-cache-limit-bytes")) {
                if let Ok(bytes) = limit.trim().parse::<u64>() {
                    if (1024 * 1024 * 1024..=10 * 1024 * 1024 * 1024).contains(&bytes) {
                        assets::set_media_cache_max_bytes(bytes);
                    }
                }
            }
            // Media is disk-backed and disposable: the cache is trimmed to a
            // size budget rather than wiped, so images the user already saw
            // stay available after a restart.
            assets::trim_media_cache();

            tauri::async_runtime::block_on(async {
                storage::secret::init_secret(
                    paths.data_dir(),
                    types::storage_keys::KEYCHAIN_SERVICE,
                    types::storage_keys::KEYCHAIN_APP_DB_KEY,
                    32,
                )
                .await
            })
            .expect("Failed to initialize app secret");

            // Start the secure loopback video server used to serve cached
            // videos over HTTP (WebKitGTK cannot play media via `asset://`).
            // Binding to ephemeral port 0 is the fallback, so startup only
            // fails if all loopback binding fails entirely.
            let video_server = Arc::new(
                tauri::async_runtime::block_on(assets::VideoServer::start())
                    .expect("Failed to start loopback video server"),
            );

            let secret = storage::secret::get_secret().expect("App secret not initialized");
            let app_db = Arc::new(storage::AppDb::initialize(
                &paths.data_file(types::storage_keys::APP_DB_FILE),
                secret,
            )?);

            let event_sink: Arc<dyn types::EventSink> =
                Arc::new(commands::AppHandleEventSink::new(handle.clone()));
            let auth_state = Arc::new(auth::AuthState::default());
            auth_state.set_deep_link_registered(deep_link_registered);

            // Break the auth -> verification cycle: start the verification-state
            // watcher whenever a Matrix client becomes ready.
            {
                let sink = event_sink.clone();
                let app_db_for_avatars = app_db.clone();
                auth_state.set_on_client_ready(Arc::new(move |client, cancelled| {
                    verification::start_verification_state_watcher(
                        sink.clone(),
                        client.clone(),
                        cancelled.clone(),
                    );
                    verification::start_verification_request_watcher(
                        sink.clone(),
                        client.clone(),
                        cancelled.clone(),
                    );
                    rooms::watch_reactions(&client, sink.clone(), cancelled.clone());
                    rooms::watch_avatar_changes(
                        &client,
                        rooms::avatars::AvatarChangeDeps {
                            app_db: app_db_for_avatars.clone(),
                            event_sink: sink.clone(),
                        },
                        cancelled,
                    );
                }));
            }

            let (trigger_state, room_worker) = rooms::start_room_update_worker(
                &paths,
                app_db.clone(),
                auth_state.clone(),
                event_sink.clone(),
            );

            // The rooms crate is Tauri-free and cannot assume a Tokio runtime is
            // running, so it returns the worker for the binder to spawn on
            // Tauri's managed async runtime.
            tauri::async_runtime::spawn(async move {
                room_worker.run().await;
            });

            app.manage(paths);
            #[cfg(desktop)]
            app.manage(background_mode);
            app.manage(app_db);
            app.manage(auth_state);
            app.manage(event_sink);
            app.manage(trigger_state);
            app.manage(video_server);
            app.manage(chat::MediaTranscodeCancellationState::default());
            Ok(())
        })
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .level_for("tracing::span", log::LevelFilter::Warn)
                .level_for("matrix_sdk", log::LevelFilter::Warn)
                .level_for("matrix_sdk_base", log::LevelFilter::Warn)
                .level_for("matrix_sdk_crypto", log::LevelFilter::Warn)
                .level_for("matrix_sdk_common", log::LevelFilter::Warn)
                .level_for("matrix_sdk_sqlite", log::LevelFilter::Warn)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(webview_media::allow_asset_on_http())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            #[cfg(desktop)]
            {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    if let Some(background) = window.try_state::<background::BackgroundModeState>()
                    {
                        if background.enabled() {
                            api.prevent_close();
                            let _ = window.hide();
                        }
                    }
                }
            }
            #[cfg(not(desktop))]
            let _ = (window, event);
        })
        .invoke_handler(tauri::generate_handler![
            commands::auth::matrix_start_oauth,
            commands::auth::matrix_complete_oauth,
            commands::auth::matrix_password_login,
            commands::auth::matrix_session_status,
            commands::auth::matrix_recovery_status,
            commands::auth::matrix_recover_with_key,
            commands::auth::matrix_logout,
            commands::auth::matrix_clear_cache_except_auth,
            commands::rooms::matrix_get_chats,
            commands::rooms::matrix_get_room_image,
            commands::rooms::matrix_get_chat_navigation,
            commands::rooms::matrix_join_room,
            commands::rooms::matrix_search_public_rooms,
            commands::rooms::matrix_set_root_space_order,
            commands::rooms::matrix_trigger_room_update,
            commands::chat::matrix_get_room_read_state,
            commands::chat::matrix_mark_room_read,
            commands::chat::matrix_track_attention_event,
            commands::chat::matrix_mark_attention_read,
            commands::chat::matrix_get_read_context,
            commands::chat::matrix_get_reply_event,
            commands::chat::matrix_get_newer_messages,
            commands::chat::matrix_get_chat_messages,
            commands::chat::matrix_get_thread_messages,
            commands::chat::matrix_get_room_members,
            commands::chat::matrix_stream_chat_messages,
            commands::chat::matrix_get_emoji_packs,
            commands::chat::matrix_get_user_avatar,
            commands::chat::matrix_resolve_media_url,
            commands::chat::matrix_get_user_profile,
            commands::chat::matrix_open_direct_chat,
            commands::chat::matrix_send_chat_message,
            commands::chat::matrix_send_media_file,
            commands::chat::matrix_get_file_size,
            commands::chat::matrix_save_pasted_file,
            commands::chat::matrix_remove_pasted_file,
            commands::chat::matrix_get_upload_limit,
            commands::chat::matrix_cancel_media_transcode,
            commands::chat::matrix_toggle_reaction,
            commands::chat::matrix_redact_message,
            commands::chat::matrix_get_pinned_events,
            commands::chat::matrix_set_message_pinned,
            commands::chat::matrix_copy_image_to_clipboard,
            commands::chat::matrix_read_clipboard_text,
            commands::chat::matrix_resolve_video_url,
            commands::chat::matrix_download_file,
            commands::verification::matrix_own_verification_status,
            commands::verification::matrix_get_user_devices,
            commands::verification::matrix_request_device_verification,
            commands::verification::matrix_get_verification_flow,
            commands::verification::matrix_accept_verification_request,
            commands::verification::matrix_start_sas_verification,
            commands::verification::matrix_accept_sas_verification,
            commands::verification::matrix_confirm_sas_verification,
            commands::theme::matrix_load_desktop_theme,
            commands::settings::matrix_get_media_cache_info,
            commands::settings::matrix_is_desktop,
            #[cfg(desktop)]
            commands::settings::matrix_get_background_mode,
            #[cfg(desktop)]
            commands::settings::matrix_set_background_mode,
            commands::settings::matrix_set_media_cache_limit,
            commands::settings::matrix_clear_media_cache,
            commands::settings::matrix_get_profile,
            commands::settings::matrix_set_display_name,
            commands::settings::matrix_set_avatar,
            commands::settings::matrix_remove_avatar,
            commands::settings::matrix_add_keyword,
            commands::settings::matrix_change_password,
            commands::settings::matrix_get_keywords,
            commands::settings::matrix_remove_keyword,
            commands::settings::matrix_room_get_keywords,
            commands::settings::matrix_room_add_keyword,
            commands::settings::matrix_room_remove_keyword,
            commands::settings::matrix_get_notification_defaults,
            commands::settings::matrix_set_notification_default,
            commands::settings::matrix_room_get_settings,
            commands::settings::matrix_room_set_notification_mode,
            commands::settings::matrix_room_set_tag,
            commands::settings::matrix_room_remove_tag,
            commands::settings::matrix_room_set_flags,
            commands::settings::matrix_room_leave,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
