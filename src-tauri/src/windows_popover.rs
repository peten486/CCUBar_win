use tauri::{AppHandle, LogicalPosition, Manager};

/// 팝오버 창의 표시/숨김을 토글.
/// force_show=true: 항상 표시. false: 현재 상태 반전.
pub fn toggle_popover(app: &AppHandle, force_show: bool) -> tauri::Result<()> {
    let window = match app.get_webview_window("popover") {
        Some(w) => w,
        None => return Ok(()),
    };

    let is_visible = window.is_visible().unwrap_or(false);

    if is_visible && !force_show {
        window.hide()?;
        return Ok(());
    }

    // 팝오버 위치 계산: 주 모니터 우하단, 작업표시줄 위
    if let Ok(Some(monitor)) = window.primary_monitor() {
        let scale  = monitor.scale_factor();
        let screen = monitor.size();                         // 물리 픽셀
        let wsize  = window.outer_size().unwrap_or_default(); // 물리 픽셀

        // 논리 픽셀로 변환
        let screen_w = screen.width  as f64 / scale;
        let screen_h = screen.height as f64 / scale;
        let win_w    = wsize.width   as f64 / scale;
        let win_h    = wsize.height  as f64 / scale;

        // 우하단 배치 (작업표시줄 높이 ~48px 확보)
        let x = screen_w - win_w - 8.0;
        let y = screen_h - win_h - 56.0;

        let _ = window.set_position(LogicalPosition::new(x, y));
    }

    window.show()?;
    window.set_focus()?;

    // Windows: 팝오버가 작업표시줄에 나타나지 않도록 WS_EX_TOOLWINDOW 설정
    #[cfg(windows)]
    set_tool_window(&window);

    Ok(())
}

/// Windows 전용: WS_EX_TOOLWINDOW 비트를 설정해 작업표시줄에서 숨김.
#[cfg(windows)]
fn set_tool_window(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongW, SetWindowLongW, GWL_EXSTYLE,
        WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    };

    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let new_style = (ex_style | WS_EX_TOOLWINDOW.0 as i32)
                & !(WS_EX_APPWINDOW.0 as i32);
            SetWindowLongW(hwnd, GWL_EXSTYLE, new_style);
        }
    }
}
