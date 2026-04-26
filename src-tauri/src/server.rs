use axum::{
    extract::State as AxumState,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tower_http::cors::{Any, CorsLayer};

use crate::state::{AppState, UsageSnapshot};

pub const SERVER_PORT: u16 = 7823;

#[derive(Clone)]
struct Ctx {
    app: AppHandle,
}

#[derive(Serialize)]
struct HealthResp {
    ok: bool,
    has_key: bool,
    has_data: bool,
    last_error: Option<String>,
}

#[derive(Deserialize)]
struct PushKeyReq {
    session_key: String,
}

#[derive(Serialize)]
struct OkResp {
    ok: bool,
}

async fn health(AxumState(ctx): AxumState<Ctx>) -> Json<HealthResp> {
    let state = ctx.app.state::<AppState>();
    let has_key = state.session_key.lock().is_some();
    let has_data = state.usage.lock().is_some();
    let last_error = state.last_error.lock().clone();
    Json(HealthResp { ok: true, has_key, has_data, last_error })
}

async fn push_session_key(
    AxumState(ctx): AxumState<Ctx>,
    Json(req): Json<PushKeyReq>,
) -> Json<OkResp> {
    let trimmed = req.session_key.trim().to_string();
    if trimmed.is_empty() {
        return Json(OkResp { ok: false });
    }

    {
        let state = ctx.app.state::<AppState>();
        let mut key = state.session_key.lock();
        let changed = key.as_deref() != Some(trimmed.as_str());
        *key = Some(trimmed.clone());
        if changed {
            // 키가 바뀌면 org_id 재발견 필요
            *state.org_id.lock() = None;
        }
    }
    // DPAPI 암호화 후 디스크 보존 → 다음 부팅 시 자동 복원
    #[cfg(windows)]
    crate::secure_store::save(&ctx.app, &trimmed);

    // 즉시 1회 폴링 트리거
    let app = ctx.app.clone();
    tauri::async_runtime::spawn(async move {
        crate::usage::poll_once(&app).await;
    });

    Json(OkResp { ok: true })
}

async fn snapshot(AxumState(ctx): AxumState<Ctx>) -> Json<Option<UsageSnapshot>> {
    let state = ctx.app.state::<AppState>();
    let snap = state.usage.lock().clone();
    Json(snap)
}

async fn clear_key(AxumState(ctx): AxumState<Ctx>) -> Json<OkResp> {
    let state = ctx.app.state::<AppState>();
    *state.session_key.lock() = None;
    *state.org_id.lock() = None;
    *state.usage.lock() = None;
    #[cfg(windows)]
    crate::secure_store::delete(&ctx.app);
    crate::tray::update_tray(&ctx.app, None);
    Json(OkResp { ok: true })
}

pub fn start_server(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let ctx = Ctx { app };
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);

        let router: Router = Router::new()
            .route("/api/health", get(health))
            .route("/api/snapshot", get(snapshot))
            .route("/api/session_key", post(push_session_key))
            .route("/api/clear", post(clear_key))
            .layer(cors)
            .with_state(ctx);

        let addr = format!("127.0.0.1:{SERVER_PORT}");
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(listener) => {
                eprintln!("[server] listening on http://{addr}");
                if let Err(e) = axum::serve(listener, router).await {
                    eprintln!("[server] error: {e}");
                }
            }
            Err(e) => eprintln!("[server] bind failed on {addr}: {e}"),
        }
    });
}
