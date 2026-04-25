use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

use crate::popover::toggle_popover;
use crate::state::{AppState, UsageSnapshot};

#[tauri::command]
pub fn get_snapshot(state: State<AppState>) -> Option<UsageSnapshot> {
    let snap = state.usage.lock().clone();
    snap
}

#[tauri::command]
pub async fn refresh_now(app: AppHandle) {
    crate::usage::poll_once(&app).await;
}

#[tauri::command]
pub fn toggle_window(app: AppHandle) -> Result<(), String> {
    toggle_popover(&app, false).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_settings(app: AppHandle) -> Result<(), String> {
    crate::settings::open_settings_window(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

/// 번들된 extension 폴더의 절대 경로를 반환.
/// 우선순위: resource_dir/extension (release) → CARGO_MANIFEST_DIR/../extension (dev) → cwd 기반
#[tauri::command]
pub fn extension_path(app: AppHandle) -> Result<String, String> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    // 1) 릴리스: 인스톨 디렉토리/extension
    if let Ok(res) = app.path().resource_dir() {
        candidates.push(res.join("extension"));
    }

    // 2) dev: src-tauri 의 부모 폴더에 있는 extension/
    #[cfg(debug_assertions)]
    {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        if let Some(parent) = manifest.parent() {
            candidates.push(parent.join("extension"));
        }
    }

    // 3) cwd 기반 fallback
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("extension"));
        if let Some(p) = cwd.parent() {
            candidates.push(p.join("extension"));
        }
    }

    for c in &candidates {
        if c.join("manifest.json").exists() {
            return Ok(c.to_string_lossy().into_owned());
        }
    }

    Err(format!(
        "extension folder not found. checked: {}",
        candidates.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(" | ")
    ))
}

/// Windows 탐색기에서 폴더 열기.
#[tauri::command]
pub fn reveal_in_explorer(path: String) -> Result<(), String> {
    std::process::Command::new("explorer")
        .arg(&path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// 브라우저로 URL 열기 ('start' 셸 명령 사용).
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", &url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// 특정 브라우저(chrome|edge)의 확장 페이지를 시도해서 직접 띄움.
#[tauri::command]
pub fn open_browser_extensions(browser: String) -> Result<(), String> {
    let (exe, url) = match browser.as_str() {
        "chrome" => ("chrome.exe",  "chrome://extensions"),
        "edge"   => ("msedge.exe", "edge://extensions"),
        other    => return Err(format!("unknown browser: {other}")),
    };
    // 'start <exe> <url>' — 설치 안 됐으면 실패
    std::process::Command::new("cmd")
        .args(["/C", "start", "", exe, url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
