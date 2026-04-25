// CCUBar popup script
const DEFAULT_PORT = 7823;

async function init() {
  // storage에서 현재 상태 읽기
  const data = await chrome.storage.local.get({
    lastStatus: null,
    lastKey: null,
    lastAttempt: null,
    bridgePort: DEFAULT_PORT,
  });

  // 포트 입력 필드
  document.getElementById("port").value = data.bridgePort;

  // 마지막 키 표시
  document.getElementById("last-key").textContent = data.lastKey
    ? data.lastKey + "..."
    : "—";

  // 마지막 시도 시각
  if (data.lastAttempt) {
    const ago = Math.round((Date.now() - data.lastAttempt) / 1000);
    document.getElementById("meta").textContent = `마지막 시도: ${ago}초 전`;
  }

  // 브리지 health check
  const statusEl = document.getElementById("status");
  try {
    const r = await fetch(`http://127.0.0.1:${data.bridgePort}/api/health`, {
      signal: AbortSignal.timeout(2000),
    });
    const j = await r.json();
    if (j.ok && j.has_key) {
      statusEl.textContent = "연결됨 (키 있음)";
      statusEl.className = "status ok";
    } else if (j.ok) {
      statusEl.textContent = "브리지 실행 중 (키 없음)";
      statusEl.className = "status waiting";
    } else {
      statusEl.textContent = "브리지 오류";
      statusEl.className = "status error";
    }
  } catch {
    statusEl.textContent = "브리지 미실행";
    statusEl.className = "status error";
  }

  // 포트 저장
  document.getElementById("save-port").addEventListener("click", async () => {
    const port = parseInt(document.getElementById("port").value, 10);
    if (port >= 1024 && port <= 65535) {
      await chrome.storage.local.set({ bridgePort: port });
      document.getElementById("meta").textContent = `포트 ${port} 저장 완료`;
    }
  });

  // 수동 Push
  document.getElementById("push-btn").addEventListener("click", async () => {
    document.getElementById("push-btn").textContent = "Push 중...";
    document.getElementById("push-btn").disabled = true;
    try {
      await chrome.runtime.sendMessage({ type: "force_push" });
      document.getElementById("meta").textContent = "Push 완료. 상태를 새로고침하세요.";
    } finally {
      document.getElementById("push-btn").textContent = "지금 키 Push";
      document.getElementById("push-btn").disabled = false;
    }
  });
}

document.addEventListener("DOMContentLoaded", init);
