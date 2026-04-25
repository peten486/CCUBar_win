use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::bridge::reqwest_client;
use crate::state::{AppState, UsageSnapshot};
use crate::tray::update_tray;

/// 30초 폴링 루프를 비동기 태스크로 시작.
pub fn start_polling(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval =
            tokio::time::interval(tokio::time::Duration::from_secs(30));
        loop {
            interval.tick().await;
            poll_once(&app).await;
        }
    });
}

/// bridge GET /api/usage를 한 번 호출하고 상태를 갱신.
pub async fn poll_once(app: &AppHandle) {
    let port = {
        let state = app.state::<AppState>();
        *state.bridge_port.lock()
    };

    let url = format!("http://127.0.0.1:{port}/api/usage");
    let client = reqwest_client();

    let result = client.get(&url).send().await;
    match result {
        Err(e) => {
            eprintln!("[usage] 브리지 연결 실패: {e}");
            let state = app.state::<AppState>();
            *state.usage.lock() = None;
            update_tray(app, None);
        }
        Ok(resp) => {
            let status = resp.status().as_u16();
            if status == 401 {
                // 키 없음 — 트레이 대기 상태
                let state = app.state::<AppState>();
                *state.usage.lock() = None;
                update_tray(app, None);
                return;
            }
            if !resp.status().is_success() {
                eprintln!("[usage] 브리지 응답 오류: HTTP {status}");
                return;
            }
            match resp.json::<UsageSnapshot>().await {
                Err(e) => eprintln!("[usage] JSON 파싱 실패: {e}"),
                Ok(snapshot) => {
                    let state = app.state::<AppState>();
                    check_thresholds(app, &snapshot);
                    *state.usage.lock() = Some(snapshot.clone());
                    update_tray(app, Some(&snapshot));

                    // 프론트엔드로 이벤트 emit
                    if let Some(win) = app.get_webview_window("popover") {
                        let _ = win.emit("ccubar:snapshot", &snapshot);
                    }
                }
            }
        }
    }
}

/// 5h 세션 사용률 임계치 알림 (75%, 90%, 세션 롤오버 시 리셋).
fn check_thresholds(app: &AppHandle, snap: &UsageSnapshot) {
    let state = app.state::<AppState>();
    let mut th = state.threshold.lock();

    // 세션 롤오버 감지 (resets_at 변경)
    if th.last_resets_at != snap.five_hour.resets_at {
        th.fired_75 = false;
        th.fired_90 = false;
        th.last_resets_at = snap.five_hour.resets_at.clone();
    }

    let u = snap.five_hour.utilization;

    if u >= 0.90 && !th.fired_90 {
        th.fired_90 = true;
        notify(app, "Claude 세션 90% 사용", "5시간 세션 쿼터가 90%에 도달했습니다.");
    } else if u >= 0.75 && !th.fired_75 {
        th.fired_75 = true;
        notify(app, "Claude 세션 75% 사용", "5시간 세션 쿼터가 75%에 도달했습니다.");
    }
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    let _ = app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}
