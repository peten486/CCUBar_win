mod bridge;
mod commands;
mod state;
mod tray;
mod usage;
mod windows_popover;

use state::AppState;
use tauri::{Manager, WindowEvent};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .manage(AppState::default())
        .setup(|app| {
            // ---- 1. 빈 포트 선택 ----
            let port = bridge::find_free_port();
            {
                let state = app.state::<AppState>();
                *state.bridge_port.lock() = port;
            }

            // ---- 2. Bridge spawn + 폴링 시작 (비동기) ----
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                match bridge::spawn_bridge(&handle, port).await {
                    Ok(()) => {
                        eprintln!("[setup] bridge 준비 완료, 폴링 시작");
                        usage::start_polling(handle);
                    }
                    Err(e) => {
                        eprintln!("[setup] bridge 실패: {e}");
                        // bridge 없이도 트레이는 표시, 폴링은 계속 재시도
                        usage::start_polling(handle);
                    }
                }
            });

            // ---- 3. 트레이 빌드 ----
            tray::build_tray(app)?;

            // ---- 4. 팝오버 blur 시 자동 숨김 ----
            if let Some(win) = app.get_webview_window("popover") {
                let win_clone = win.clone();
                win.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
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
            commands::quit_app,
        ])
        .run(tauri::generate_context!())
        .expect("CCUBar 실행 실패");
}
