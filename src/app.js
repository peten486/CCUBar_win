// CCUBar — 팝오버 프론트엔드 (Vanilla JS, Tauri v2 global API)
// withGlobalTauri: true → window.__TAURI__ 전역 사용

const { invoke, listen } = (() => {
  if (window.__TAURI__) {
    return {
      invoke: window.__TAURI__.core.invoke,
      listen: window.__TAURI__.event.listen,
    };
  }
  // 브라우저 개발 환경 fallback (더미)
  return {
    invoke: async () => null,
    listen: async () => {},
  };
})();

// ── 카운트다운 타이머 관리 ──
const _timers = {};

function startCountdown(id, resetsAt, targetEl) {
  if (_timers[id]) clearInterval(_timers[id]);
  if (!resetsAt) { targetEl.textContent = ""; return; }

  function tick() {
    const diff = new Date(resetsAt) - Date.now();
    if (diff <= 0) {
      targetEl.textContent = "곧 리셋";
      clearInterval(_timers[id]);
      return;
    }
    const h = Math.floor(diff / 3_600_000);
    const m = Math.floor((diff % 3_600_000) / 60_000);
    targetEl.textContent = h > 0
      ? `${h}시간 ${m}분 후 리셋`
      : `${m}분 후 리셋`;
  }
  tick();
  _timers[id] = setInterval(tick, 1000);
}

// ── 사용률 → CSS 클래스 ──
function tierClass(util) {
  if (util >= 0.85) return "red";
  if (util >= 0.60) return "orange";
  return "green";
}

// ── 카드 업데이트 ──
function updateCard(pctId, barId, cdId, quota) {
  const pctEl = document.getElementById(pctId);
  const barEl = document.getElementById(barId);
  const cdEl  = document.getElementById(cdId);

  if (!quota) {
    pctEl.textContent  = "—";
    pctEl.className    = "card-pct";
    barEl.style.width  = "0%";
    barEl.className    = "bar-fill";
    cdEl.textContent   = "";
    return;
  }

  const u    = Math.min(1, Math.max(0, quota.utilization));
  const pct  = Math.round(u * 100);
  const cls  = tierClass(u);

  pctEl.textContent  = `${pct}%`;
  pctEl.className    = `card-pct ${cls}`;
  barEl.style.width  = `${pct}%`;
  barEl.className    = `bar-fill ${cls}`;

  startCountdown(cdId, quota.resets_at, cdEl);
}

// ── 전체 렌더링 ──
function render(snapshot) {
  const dot    = document.getElementById("status-dot");
  const banner = document.getElementById("error-banner");

  if (!snapshot) {
    dot.className = "status-dot waiting";
    banner.textContent = "세션 키를 기다리는 중입니다. 브라우저에서 claude.ai에 로그인하고 확장이 설치되어 있는지 확인하세요.";
    banner.classList.add("visible");
    updateCard("pct-5h",  "bar-5h",  "cd-5h",  null);
    updateCard("pct-7d",  "bar-7d",  "cd-7d",  null);
    updateCard("pct-7ds", "bar-7ds", "cd-7ds", null);
    return;
  }

  banner.classList.remove("visible");

  const fiveHour = snapshot.five_hour;
  const u = fiveHour?.utilization ?? 0;
  dot.className = `status-dot ${tierClass(u) === "red" ? "error" : "connected"}`;

  updateCard("pct-5h",  "bar-5h",  "cd-5h",  snapshot.five_hour);
  updateCard("pct-7d",  "bar-7d",  "cd-7d",  snapshot.seven_day);
  updateCard("pct-7ds", "bar-7ds", "cd-7ds", snapshot.seven_day_sonnet);
}

// ── 초기 로드 ──
async function init() {
  const snapshot = await invoke("get_snapshot");
  render(snapshot);

  // Tauri 이벤트: 폴링마다 snapshot 수신
  await listen("ccubar:snapshot", (event) => {
    render(event.payload);
  });
}

// ── 버튼 이벤트 ──
document.getElementById("btn-refresh").addEventListener("click", async () => {
  const btn = document.getElementById("btn-refresh");
  btn.textContent = "...";
  btn.disabled = true;
  try {
    await invoke("refresh_now");
    const snapshot = await invoke("get_snapshot");
    render(snapshot);
  } finally {
    btn.textContent = "새로고침";
    btn.disabled = false;
  }
});

document.getElementById("btn-quit").addEventListener("click", () => {
  invoke("quit_app");
});

// 시작
init().catch(console.error);
