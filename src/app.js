// CCUBar — 팝오버 프론트엔드 (Vanilla JS, Tauri v2 global API)

const { invoke, listen } = (() => {
  if (window.__TAURI__) {
    return {
      invoke: window.__TAURI__.core.invoke,
      listen: window.__TAURI__.event.listen,
    };
  }
  return {
    invoke: async () => null,
    listen: async () => {},
  };
})();

// ─── i18n ─────────────────────────────────────────
const I18N = {
  ko: {
    five_hour:        "5시간 세션",
    seven_day:        "7일 주간",
    seven_day_sonnet: "7일 Sonnet",
    waiting:          "대기 중...",
    refresh:          "새로고침",
    quit:             "종료",
    resets_soon:      "곧 리셋",
    h:                "시간",
    m:                "분",
    in:               "후 리셋",
    no_key_banner:    "세션 키를 기다리는 중입니다. 브라우저에서 claude.ai에 로그인하고 확장이 설치되어 있는지 확인하세요.",
  },
  en: {
    five_hour:        "5-hour session",
    seven_day:        "Weekly (7-day)",
    seven_day_sonnet: "Sonnet 7-day",
    waiting:          "waiting…",
    refresh:          "Refresh",
    quit:             "Quit",
    resets_soon:      "resetting soon",
    h:                "h",
    m:                "m",
    in:               "until reset",
    no_key_banner:    "Waiting for session key. Sign in to claude.ai and make sure the extension is installed.",
  },
  ja: {
    five_hour:        "5時間セッション",
    seven_day:        "週間 (7日)",
    seven_day_sonnet: "Sonnet 7日",
    waiting:          "待機中…",
    refresh:          "更新",
    quit:             "終了",
    resets_soon:      "間もなくリセット",
    h:                "時間",
    m:                "分",
    in:               "後にリセット",
    no_key_banner:    "セッションキーを待っています。claude.ai にサインインし、拡張機能がインストールされているか確認してください。",
  },
};

let lang = "ko";
const t = (k) => I18N[lang]?.[k] ?? k;

function applyI18n() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach(el => {
    el.textContent = t(el.getAttribute("data-i18n"));
  });
  document.querySelectorAll("[data-i18n-title]").forEach(el => {
    el.title = t(el.getAttribute("data-i18n-title"));
  });
}

// ─── 카운트다운 타이머 관리 ──────────────────────
const _timers = {};
const _resetsAt = {};

function startCountdown(id, resetsAt, targetEl) {
  if (_timers[id]) clearInterval(_timers[id]);
  _resetsAt[id] = resetsAt;
  if (!resetsAt) { targetEl.textContent = ""; return; }

  function tick() {
    const diff = new Date(resetsAt) - Date.now();
    if (diff <= 0) {
      targetEl.textContent = t("resets_soon");
      clearInterval(_timers[id]);
      return;
    }
    const h = Math.floor(diff / 3_600_000);
    const m = Math.floor((diff % 3_600_000) / 60_000);
    targetEl.textContent = h > 0
      ? `${h}${t("h")} ${m}${t("m")} ${t("in")}`
      : `${m}${t("m")} ${t("in")}`;
  }
  tick();
  _timers[id] = setInterval(tick, 1000);
}

// ─── 사용률 → CSS 클래스 ──────────────────────────
function tierClass(util) {
  if (util >= 0.85) return "red";
  if (util >= 0.60) return "orange";
  return "green";
}

// ─── 카드 업데이트 ────────────────────────────────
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

// ─── 전체 렌더링 ──────────────────────────────────
let _lastSnapshot = null;
function render(snapshot) {
  _lastSnapshot = snapshot;
  const dot    = document.getElementById("status-dot");
  const banner = document.getElementById("error-banner");

  if (!snapshot) {
    dot.className = "status-dot waiting";
    banner.textContent = t("no_key_banner");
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

// ─── 초기 로드 ───────────────────────────────────
async function init() {
  // 언어 로드
  try {
    const s = await invoke("get_settings");
    lang = s.language || "ko";
  } catch {}
  applyI18n();

  const snapshot = await invoke("get_snapshot");
  render(snapshot);

  // Tauri 이벤트
  await listen("ccubar:snapshot", (event) => {
    render(event.payload);
  });
  await listen("ccubar:settings", (event) => {
    const s = event.payload || {};
    if (s.language && s.language !== lang) {
      lang = s.language;
      applyI18n();
      // 카운트다운 텍스트도 새 언어로 갱신
      render(_lastSnapshot);
    }
  });
}

// ─── 버튼 이벤트 ─────────────────────────────────
document.getElementById("btn-refresh").addEventListener("click", async () => {
  const btn = document.getElementById("btn-refresh");
  btn.classList.add("spin");
  btn.disabled = true;
  try {
    await invoke("refresh_now");
    const snapshot = await invoke("get_snapshot");
    render(snapshot);
  } finally {
    btn.classList.remove("spin");
    btn.disabled = false;
  }
});

document.getElementById("btn-quit").addEventListener("click", () => {
  invoke("quit_app");
});

init().catch(console.error);
