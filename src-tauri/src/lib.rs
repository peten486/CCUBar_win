mod commands;
mod glyphs;
mod popover;
#[cfg(windows)]
mod secure_store;
mod server;
mod settings;
mod state;
#[cfg(windows)]
mod taskbar_icon;
mod tray;
mod usage;

use settings::SettingsStore;
use state::AppState;
use tauri::{Manager, WindowEvent};

const BLUR_HIDE_GUARD_MS: u64 = 300;

pub fn run() {
    // Windows: 첫 윈도우 생성 전 AppUserModelID를 unique한 값으로 설정.
    // shortcut(번들 .ico에 박힌 정적 아이콘)과의 작업표시줄 그룹 바인딩을 끊어
    // Windows가 작업표시줄 아이콘으로 우리의 동적 window icon을 사용하도록 강제.
    #[cfg(windows)]
    unsafe {
        let aumid = format!("xyz.peten.ccubar-app.runtime.{}", std::process::id());
        let _ = taskbar_icon::set_app_user_model_id(&aumid);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(AppState::default())
        .manage(SettingsStore::default())
        .setup(|app| {
            // 디스크에서 설정 로드 → manage된 SettingsStore에 적용
            let initial = settings::load_from_disk(&app.handle().clone());
            *app.state::<SettingsStore>().current.lock() = initial.clone();
            // autostart 상태 동기화 (저장값과 OS 상태 일치 시키기)
            use tauri_plugin_autostart::ManagerExt;
            let mgr = app.autolaunch();
            if initial.autostart {
                let _ = mgr.enable();
            } else {
                let _ = mgr.disable();
            }
            // HTTP 서버 (확장이 sessionKey를 push)
            server::start_server(app.handle().clone());
            // claude.ai 폴링 루프
            usage::start_polling(app.handle().clone());

            // 디스크에 보존된 sessionKey 복원 (재부팅 후 즉시 복구)
            #[cfg(windows)]
            if let Some(key) = secure_store::load(&app.handle().clone()) {
                *app.state::<AppState>().session_key.lock() = Some(key);
                let h = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    usage::poll_once(&h).await;
                });
            }
            // 트레이 (시스템 트레이/알림 영역)
            tray::build_tray(app)?;

            // 시작 직후 widget 창 아이콘을 "대기 상태"로 적용
            // (minimize 전에 적용해야 Windows가 작업표시줄 캐시를 동적 아이콘으로 잠금)
            tray::update_tray(&app.handle().clone(), None);

            // 작업표시줄에 표시되는 widget 창
            //   - 시작 시 최소화 (트레이 모드처럼 백그라운드)
            //   - 닫기(X) 누르면 종료 대신 최소화 → 작업표시줄 entry 유지
            if let Some(widget) = app.get_webview_window("widget") {
                let _ = widget.minimize();
                let widget_clone = widget.clone();
                widget.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = widget_clone.minimize();
                    }
                });
            }

            // 최초 실행 환영 창 — 마커 파일이 권위 있는 기준
            // (settings.json이 손상되어도 마커 파일이 있으면 다시 표시 안 함)
            if !settings::is_welcome_done(&app.handle().clone()) {
                let _ = settings::open_welcome_window(app.handle());
            }

            // 팝오버 blur 시 자동 숨김 — show 직후 ~300ms는 디바운스
            if let Some(win) = app.get_webview_window("popover") {
                let win_clone = win.clone();
                let app_handle = app.handle().clone();
                win.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
                        let shown_at = {
                            let state = app_handle.state::<AppState>();
                            let v = *state.popover_shown_at.lock();
                            v
                        };
                        let now = popover::now_ms();
                        if let Some(ts) = shown_at {
                            if now.saturating_sub(ts) < BLUR_HIDE_GUARD_MS {
                                return; // 디바운스: 방금 show했으면 무시
                            }
                        }
                        let _ = win_clone.hide();
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::refresh_now,
            commands::toggle_window,
            commands::open_settings,
            commands::quit_app,
            commands::extension_path,
            commands::reveal_in_explorer,
            commands::open_url,
            commands::open_browser_extensions,
            settings::get_settings,
            settings::set_settings,
            settings::get_runtime_info,
            settings::detect_browsers,
            settings::mark_welcome_done_cmd,
            settings::reset_welcome_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("CCUBar 실행 실패");
}
