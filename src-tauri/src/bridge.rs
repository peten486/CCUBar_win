use std::net::TcpListener;
use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;

/// 운영체제가 할당하는 빈 포트를 찾아 반환.
/// TcpListener를 즉시 drop해 포트를 해제 — Flask가 동일 포트를 바인딩할 수 있음.
pub fn find_free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("포트 탐색 실패");
    listener.local_addr().unwrap().port()
}

/// bridge 프로세스(Python Flask)를 sidecar로 spawn.
/// Tauri의 externalBin에 등록된 `claude_usage_bridge` 바이너리를 사용.
pub async fn spawn_bridge(app: &AppHandle, port: u16) -> Result<(), String> {
    let sidecar_cmd = app
        .shell()
        .sidecar("claude_usage_bridge")
        .map_err(|e| format!("sidecar not found: {e}"))?
        .args(["--port", &port.to_string()]);

    let (_rx, _child) = sidecar_cmd
        .spawn()
        .map_err(|e| format!("bridge spawn 실패: {e}"))?;

    // Flask가 바인딩될 때까지 잠시 대기
    tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

    // health check
    let client = reqwest_client();
    for attempt in 0..5 {
        match client
            .get(format!("http://127.0.0.1:{port}/api/health"))
            .timeout(std::time::Duration::from_secs(2))
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => {
                eprintln!("[bridge] 준비 완료 (포트 {port})");
                return Ok(());
            }
            _ => {
                tokio::time::sleep(tokio::time::Duration::from_millis(500 * (attempt + 1))).await;
            }
        }
    }

    Err(format!("bridge health check 실패 (포트 {port})"))
}

pub fn reqwest_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("HTTP client 생성 실패")
}
