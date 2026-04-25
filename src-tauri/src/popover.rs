use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, LogicalPosition, Manager};

use crate::state::AppState;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn toggle_popover(app: &AppHandle, force_show: bool) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("popover") else {
        return Ok(());
    };

    let is_visible = window.is_visible().unwrap_or(false);
    if is_visible && !force_show {
        window.hide()?;
        return Ok(());
    }

    if let Ok(Some(monitor)) = window.primary_monitor() {
        let scale  = monitor.scale_factor();
        let screen = monitor.size();
        let wsize  = window.outer_size().unwrap_or_default();

        let screen_w = screen.width  as f64 / scale;
        let screen_h = screen.height as f64 / scale;
        let win_w    = wsize.width   as f64 / scale;
        let win_h    = wsize.height  as f64 / scale;

        let x = screen_w - win_w - 8.0;
        let y = screen_h - win_h - 56.0;
        let _ = window.set_position(LogicalPosition::new(x, y));
    }

    // show 시점을 기록해 blur-hide 핸들러가 ~300ms 동안은 무시하도록.
    {
        let state = app.state::<AppState>();
        *state.popover_shown_at.lock() = Some(now_ms());
    }

    window.show()?;
    window.set_focus()?;
    Ok(())
}
