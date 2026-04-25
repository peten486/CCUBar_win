use tauri::{AppHandle, Manager, State};

use crate::state::{AppState, UsageSnapshot};
use crate::windows_popover::toggle_popover;

/// 현재 캐시된 사용량 스냅샷 반환 (없으면 null).
#[tauri::command]
pub fn get_snapshot(state: State<AppState>) -> Option<UsageSnapshot> {
    state.usage.lock().clone()
}

/// 즉시 새로고침 (비동기).
#[tauri::command]
pub async fn refresh_now(app: AppHandle) {
    crate::usage::poll_once(&app).await;
}

/// 팝오버 표시/숨김 토글.
#[tauri::command]
pub fn toggle_window(app: AppHandle) -> Result<(), String> {
    toggle_popover(&app, false).map_err(|e| e.to_string())
}

/// 앱 종료.
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
