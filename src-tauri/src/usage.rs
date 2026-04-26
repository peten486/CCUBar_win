use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::state::{AppState, UsageSnapshot};
use crate::tray::update_tray;

const MIN_POLL_SECS: u64 = 10;
const MAX_POLL_SECS: u64 = 3600;

const UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
     (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

fn current_poll_interval(app: &AppHandle) -> u64 {
    let store = app.state::<crate::settings::SettingsStore>();
    let raw = store.current.lock().poll_interval_secs as u64;
    raw.clamp(MIN_POLL_SECS, MAX_POLL_SECS)
}

pub fn start_polling(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // 매 tick마다 settings에서 폴링 간격 동적 조회 — 사용자가 설정창에서 바꾸면 즉시 반영
        loop {
            let secs = current_poll_interval(&app);
            tokio::time::sleep(Duration::from_secs(secs)).await;
            let _ = poll_once(&app).await;
        }
    });
}

pub async fn poll_once(app: &AppHandle) {
    let key = {
        let state = app.state::<AppState>();
        let v = state.session_key.lock().clone();
        v
    };
    let Some(key) = key else { return; };

    let client = match build_client() {
        Ok(c) => c,
        Err(e) => {
            set_error(app, format!("client build: {e}"));
            return;
        }
    };

    // 1. org_id 확보 (캐시된 값 우선)
    let org_id = {
        let state = app.state::<AppState>();
        let v = state.org_id.lock().clone();
        v
    };
    let org_id = match org_id {
        Some(id) => id,
        None => match fetch_org_id(&client, &key).await {
            Ok(id) => {
                let state = app.state::<AppState>();
                *state.org_id.lock() = Some(id.clone());
                id
            }
            Err(e) => {
                set_error(app, format!("org: {e}"));
                return;
            }
        },
    };

    // 2. usage 호출
    match fetch_usage(&client, &key, &org_id).await {
        Ok(snapshot) => {
            let state = app.state::<AppState>();
            check_thresholds(app, &snapshot);
            *state.usage.lock() = Some(snapshot.clone());
            *state.last_poll_at.lock() = Some(now_ms());
            *state.last_error.lock() = None;
            update_tray(app, Some(&snapshot));
            if let Some(win) = app.get_webview_window("popover") {
                let _ = win.emit("ccubar:snapshot", &snapshot);
            }
        }
        Err(PollError::Auth) => {
            // 키가 만료됨 — 메모리 + 디스크 둘 다 제거
            let state = app.state::<AppState>();
            *state.session_key.lock() = None;
            *state.org_id.lock() = None;
            *state.usage.lock() = None;
            #[cfg(windows)]
            crate::secure_store::delete(app);
            update_tray(app, None);
            set_error(app, "session expired".into());
        }
        Err(PollError::Other(e)) => {
            set_error(app, format!("usage: {e}"));
        }
    }
}

#[derive(Debug)]
enum PollError {
    Auth,
    Other(String),
}

fn build_client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(UA)
        .timeout(Duration::from_secs(15))
        .build()
}

async fn fetch_org_id(client: &reqwest::Client, key: &str) -> Result<String, String> {
    let r = client
        .get("https://claude.ai/api/organizations")
        .header("Cookie", format!("sessionKey={key}"))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if r.status() == reqwest::StatusCode::UNAUTHORIZED
        || r.status() == reqwest::StatusCode::FORBIDDEN
    {
        return Err(format!("auth {}", r.status()));
    }
    if !r.status().is_success() {
        return Err(format!("HTTP {}", r.status()));
    }
    let arr: Vec<serde_json::Value> = r.json().await.map_err(|e| e.to_string())?;
    if arr.is_empty() {
        return Err("no orgs".into());
    }
    let chosen = arr
        .iter()
        .find(|o| {
            o.get("capabilities")
                .and_then(|c| c.as_array())
                .map(|a| a.iter().any(|v| v == "chat"))
                .unwrap_or(false)
        })
        .unwrap_or(&arr[0]);
    let id = chosen
        .get("uuid")
        .and_then(|v| v.as_str())
        .ok_or("no uuid")?
        .to_string();
    Ok(id)
}

async fn fetch_usage(
    client: &reqwest::Client,
    key: &str,
    org_id: &str,
) -> Result<UsageSnapshot, PollError> {
    let url = format!("https://claude.ai/api/organizations/{org_id}/usage");
    let r = client
        .get(&url)
        .header("Cookie", format!("sessionKey={key}"))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| PollError::Other(e.to_string()))?;
    if r.status() == reqwest::StatusCode::UNAUTHORIZED
        || r.status() == reqwest::StatusCode::FORBIDDEN
    {
        return Err(PollError::Auth);
    }
    if !r.status().is_success() {
        return Err(PollError::Other(format!("HTTP {}", r.status())));
    }
    let body = r
        .text()
        .await
        .map_err(|e| PollError::Other(e.to_string()))?;

    let mut snap: UsageSnapshot = serde_json::from_str(&body)
        .map_err(|e| PollError::Other(format!("decode: {e}")))?;

    // claude.ai는 utilization을 0~100 스케일로 반환 — 0~1로 정규화
    normalize_utilization(&mut snap.five_hour);
    normalize_utilization(&mut snap.seven_day);
    normalize_utilization(&mut snap.seven_day_sonnet);

    Ok(snap)
}

fn normalize_utilization(q: &mut crate::state::QuotaData) {
    if q.utilization > 1.5 {
        q.utilization /= 100.0;
    }
    q.utilization = q.utilization.clamp(0.0, 1.0);
}

fn set_error(app: &AppHandle, msg: String) {
    eprintln!("[poll] {msg}");
    let state = app.state::<AppState>();
    *state.last_error.lock() = Some(msg);
    *state.last_poll_at.lock() = Some(now_ms());
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn check_thresholds(app: &AppHandle, snap: &UsageSnapshot) {
    let state = app.state::<AppState>();
    let mut th = state.threshold.lock();

    if th.last_resets_at != snap.five_hour.resets_at {
        th.fired_75 = false;
        th.fired_90 = false;
        th.last_resets_at = snap.five_hour.resets_at.clone();
    }

    let u = snap.five_hour.utilization;
    let lang = {
        let store = app.state::<crate::settings::SettingsStore>();
        let v = store.current.lock().language.clone();
        v
    };
    if u >= 0.90 && !th.fired_90 {
        th.fired_90 = true;
        let (title, body) = notif_text(90, &lang);
        notify(app, title, body);
    } else if u >= 0.75 && !th.fired_75 {
        th.fired_75 = true;
        let (title, body) = notif_text(75, &lang);
        notify(app, title, body);
    }
}

fn notif_text(threshold: u32, lang: &str) -> (&'static str, &'static str) {
    match (threshold, lang) {
        (75, "en") => ("Claude session 75% used", "Your 5-hour session quota has reached 75%."),
        (75, "ja") => ("Claude セッション 75% 使用", "5時間セッションのクォータが 75% に達しました。"),
        (75, _)    => ("Claude 세션 75% 사용", "5시간 세션 쿼터가 75%에 도달했습니다."),
        (90, "en") => ("Claude session 90% used", "Your 5-hour session quota has reached 90%."),
        (90, "ja") => ("Claude セッション 90% 使用", "5時間セッションのクォータが 90% に達しました。"),
        (90, _)    => ("Claude 세션 90% 사용", "5시간 세션 쿼터가 90%에 도달했습니다."),
        _ => ("CCUBar", ""),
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
