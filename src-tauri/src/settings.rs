use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::server::SERVER_PORT;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub language: String,                // "ko" | "en"
    pub autostart: bool,
    pub poll_interval_secs: u32,
    pub notify_at_75: bool,
    pub notify_at_90: bool,
    #[serde(default)]
    pub preferred_browser: Option<String>, // "chrome" | "edge" | None
    #[serde(default)]
    pub welcome_done: bool,                // 최초 실행 환영 화면 표시 여부
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "ko".into(),
            autostart: false,
            poll_interval_secs: 60,
            notify_at_75: true,
            notify_at_90: true,
            preferred_browser: None,
            welcome_done: false,
        }
    }
}

#[derive(Default)]
pub struct SettingsStore {
    pub current: Mutex<Settings>,
}

#[derive(Serialize)]
pub struct RuntimeInfo {
    pub server_port: u16,
    pub has_key: bool,
    pub has_data: bool,
    pub last_error: Option<String>,
    pub last_poll_at_ms: Option<u64>,
    pub version: String,
}

fn config_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| {
        let _ = std::fs::create_dir_all(&d);
        d
    })
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    config_dir(app).map(|d| d.join("settings.json"))
}

fn settings_backup_path(app: &AppHandle) -> Option<PathBuf> {
    config_dir(app).map(|d| d.join("settings.json.bak"))
}

/// app_config_dir/.welcome_done — onboarding 완료의 권위 있는 표식.
/// settings.json이 손상되어도 이 파일이 살아 있으면 welcome 마법사 다시 안 뜸.
pub fn welcome_marker_path(app: &AppHandle) -> Option<PathBuf> {
    config_dir(app).map(|d| d.join(".welcome_done"))
}

pub fn is_welcome_done(app: &AppHandle) -> bool {
    welcome_marker_path(app).map(|p| p.exists()).unwrap_or(false)
}

pub fn mark_welcome_done(app: &AppHandle) {
    if let Some(p) = welcome_marker_path(app) {
        if let Err(e) = std::fs::write(&p, b"") {
            log_error(&format!("[settings] write welcome marker failed: {e}"));
        }
    }
}

pub fn unmark_welcome_done(app: &AppHandle) {
    if let Some(p) = welcome_marker_path(app) {
        let _ = std::fs::remove_file(&p);
    }
}

pub fn load_from_disk(app: &AppHandle) -> Settings {
    let Some(p) = settings_path(app) else { return Settings::default(); };

    // 1) 정상 파일 시도
    if let Ok(text) = std::fs::read_to_string(&p) {
        match serde_json::from_str::<Settings>(&text) {
            Ok(s) => return s,
            Err(e) => log_error(&format!("[settings] parse main failed: {e}; trying backup")),
        }
    }
    // 2) 백업 시도
    if let Some(bak) = settings_backup_path(app) {
        if let Ok(text) = std::fs::read_to_string(&bak) {
            match serde_json::from_str::<Settings>(&text) {
                Ok(s) => {
                    log_error("[settings] loaded from backup");
                    return s;
                }
                Err(e) => log_error(&format!("[settings] parse backup failed: {e}; default")),
            }
        }
    }
    // 3) 디폴트
    Settings::default()
}

fn save_to_disk(app: &AppHandle, s: &Settings) {
    let Some(path) = settings_path(app) else { return; };
    let Ok(json) = serde_json::to_string_pretty(s) else {
        log_error("[settings] serialize failed");
        return;
    };

    // 1) tmp에 쓰고 rename → NTFS atomic
    let tmp = path.with_extension("json.tmp");
    if let Err(e) = std::fs::write(&tmp, &json) {
        log_error(&format!("[settings] write tmp {} failed: {e}", tmp.display()));
        return;
    }
    if let Err(e) = std::fs::rename(&tmp, &path) {
        log_error(&format!("[settings] rename {} failed: {e}", path.display()));
        let _ = std::fs::remove_file(&tmp);
        return;
    }

    // 2) 백업 갱신 (성공한 마지막 상태 보존)
    if let Some(bak) = settings_backup_path(app) {
        if let Err(e) = std::fs::copy(&path, &bak) {
            log_error(&format!("[settings] backup copy failed: {e}"));
        }
    }
}

fn log_error(msg: &str) {
    if let Ok(temp) = std::env::var("TEMP") {
        use std::io::Write;
        let path = std::path::Path::new(&temp).join("ccubar_icon.log");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(f, "{msg}");
        }
    }
}

#[tauri::command]
pub fn get_settings(store: State<SettingsStore>) -> Settings {
    store.current.lock().clone()
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    store: State<SettingsStore>,
    settings: Settings,
) -> Result<(), String> {
    // autostart 변경사항 OS에 적용
    let mgr = app.autolaunch();
    let was_enabled = mgr.is_enabled().unwrap_or(false);
    if settings.autostart && !was_enabled {
        let _ = mgr.enable();
    } else if !settings.autostart && was_enabled {
        let _ = mgr.disable();
    }

    *store.current.lock() = settings.clone();
    save_to_disk(&app, &settings);
    // 트레이 메뉴 텍스트 갱신
    crate::tray::update_menu_language(&app, &settings.language);
    // 트레이 툴팁도 새 언어로 갱신 (현재 snapshot 재사용)
    let snap = {
        let st = app.state::<crate::state::AppState>();
        let v = st.usage.lock().clone();
        v
    };
    crate::tray::update_tray(&app, snap.as_ref());
    // 모든 창에 설정 변경 통보 (언어 변경 즉시 반영용)
    let _ = app.emit("ccubar:settings", &settings);
    Ok(())
}

#[tauri::command]
pub fn mark_welcome_done_cmd(app: AppHandle) {
    mark_welcome_done(&app);
}

#[tauri::command]
pub fn reset_welcome_cmd(app: AppHandle) {
    unmark_welcome_done(&app);
}

#[tauri::command]
pub fn get_runtime_info(state: State<AppState>) -> RuntimeInfo {
    let has_key = state.session_key.lock().is_some();
    let has_data = state.usage.lock().is_some();
    let last_error = state.last_error.lock().clone();
    let last_poll_at_ms = *state.last_poll_at.lock();
    RuntimeInfo {
        server_port: SERVER_PORT,
        has_key,
        has_data,
        last_error,
        last_poll_at_ms,
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[derive(Serialize)]
pub struct DetectedBrowsers {
    pub chrome: bool,
    pub edge: bool,
}

#[tauri::command]
pub fn detect_browsers() -> DetectedBrowsers {
    fn exists(rel_paths: &[&str]) -> bool {
        let pf86 = std::env::var("ProgramFiles(x86)").unwrap_or_default();
        let pf   = std::env::var("ProgramFiles").unwrap_or_default();
        let lapp = std::env::var("LocalAppData").unwrap_or_default();
        let bases = [pf.as_str(), pf86.as_str(), lapp.as_str()];
        for base in bases.iter().filter(|b| !b.is_empty()) {
            for rel in rel_paths {
                let p = std::path::Path::new(base).join(rel);
                if p.exists() { return true; }
            }
        }
        false
    }
    DetectedBrowsers {
        chrome: exists(&[r"Google\Chrome\Application\chrome.exe"]),
        edge:   exists(&[r"Microsoft\Edge\Application\msedge.exe"]),
    }
}

pub fn open_welcome_window(app: &AppHandle) -> tauri::Result<()> {
    if let Some(win) = app.get_webview_window("welcome") {
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(
        app,
        "welcome",
        tauri::WebviewUrl::App("welcome.html".into()),
    )
    .title("Welcome to CCUBar")
    .inner_size(480.0, 540.0)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .skip_taskbar(false)
    .center()
    .build()?;
    Ok(())
}

pub fn open_settings_window(app: &AppHandle) -> tauri::Result<()> {
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.show();
        let _ = win.set_focus();
        return Ok(());
    }

    tauri::WebviewWindowBuilder::new(
        app,
        "settings",
        tauri::WebviewUrl::App("settings.html".into()),
    )
    .title("CCUBar Settings")
    .inner_size(440.0, 480.0)
    .resizable(false)
    .minimizable(false)
    .maximizable(false)
    .skip_taskbar(false)
    .build()?;

    Ok(())
}
