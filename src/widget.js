const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const I18N = {
  ko: {
    title:           "Claude Code 사용량",
    online:          "Online",
    offline:         "Offline",
    five_hour:       "5시간 세션",
    seven_day:       "주간 (7일)",
    seven_day_sonnet:"Sonnet 7일",
    used:            "사용",
    auto:            "자동",
    refresh:         "새로고침",
    waiting:         "대기 중…",
    resets_soon:     "곧 리셋",
    in:              "후 리셋",
    just_now:        "방금",
    sec_ago:         "초 전",
    min_ago:         "분 전",
    hour_ago:        "시간 전",
    day_ago:         "일 전",
    h:               "시간",
    m:               "분",
    d:               "일",
  },
  en: {
    title:           "Claude Code Usage",
    online:          "Online",
    offline:         "Offline",
    five_hour:       "5-hour session",
    seven_day:       "Weekly (7-day)",
    seven_day_sonnet:"Sonnet 7-day",
    used:            "used",
    auto:            "Auto",
    refresh:         "Refresh",
    waiting:         "waiting…",
    resets_soon:     "resetting soon",
    in:              "until reset",
    just_now:        "just now",
    sec_ago:         "s ago",
    min_ago:         "m ago",
    hour_ago:        "h ago",
    day_ago:         "d ago",
    h:               "h",
    m:               "m",
    d:               "d",
  },
  ja: {
    title:           "Claude Code 使用量",
    online:          "Online",
    offline:         "Offline",
    five_hour:       "5時間セッション",
    seven_day:       "週間 (7日)",
    seven_day_sonnet:"Sonnet 7日",
    used:            "使用",
    auto:            "自動",
    refresh:         "更新",
    waiting:         "待機中…",
    resets_soon:     "間もなくリセット",
    in:              "後にリセット",
    just_now:        "たった今",
    sec_ago:         "秒前",
    min_ago:         "分前",
    hour_ago:        "時間前",
    day_ago:         "日前",
    h:               "時間",
    m:               "分",
    d:               "日",
  },
};

let lang = "ko";
const t = (k) => I18N[lang]?.[k] ?? k;

function applyI18n() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach(el => {
    const key = el.getAttribute("data-i18n");
    if (key && key !== "waiting") el.textContent = t(key);
  });
}

function tier(u) {
  if (u >= 0.85) return "red";
  if (u >= 0.60) return "orange";
  return "green";
}

function fmtCountdown(resetsAt) {
  if (!resetsAt) return "";
  const diff = new Date(resetsAt) - Date.now();
  if (diff <= 0) return t("resets_soon");
  const h = Math.floor(diff / 3_600_000);
  const m = Math.floor((diff % 3_600_000) / 60_000);
  const d = Math.floor(h / 24);
  if (d > 0) {
    return `${d}${t("d")} ${h - d*24}${t("h")} ${t("in")}`;
  }
  return h > 0 ? `${h}${t("h")} ${m}${t("m")} ${t("in")}` : `${m}${t("m")} ${t("in")}`;
}

function fmtAgo(ts) {
  if (!ts) return "—";
  const s = Math.floor(Math.max(0, Date.now() - ts) / 1000);
  if (s < 5)  return t("just_now");
  if (s < 60) return `${s}${t("sec_ago")}`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}${t("min_ago")}`;
  const h = Math.floor(m / 60);
  return `${h}${t("hour_ago")}`;
}

let lastSyncTs = null;
let syncInterval = null;

function startSyncTicker() {
  if (syncInterval) clearInterval(syncInterval);
  syncInterval = setInterval(() => {
    document.getElementById("last-sync").textContent = fmtAgo(lastSyncTs);
  }, 1000);
}

function renderPrimary(q) {
  const big = document.getElementById("big-pct");
  const bar = document.getElementById("bar-5h");
  const cd  = document.getElementById("cd-5h");
  const pill = document.getElementById("status-pill");
  const stat = document.getElementById("status-text");

  if (!q || typeof q.utilization !== "number") {
    big.textContent = "--";
    big.className = "big";
    bar.style.width = "0%";
    bar.className = "bar-fill";
    cd.textContent = t("waiting");
    pill.className = "status-pill warn";
    stat.textContent = t("offline");
    return;
  }
  const u = Math.min(1, Math.max(0, q.utilization));
  const pct = Math.round(u * 100);
  const cls = tier(u);
  big.textContent = `${pct}%`;
  big.className = `big ${cls}`;
  bar.style.width = `${pct}%`;
  bar.className = `bar-fill ${cls}`;
  cd.textContent = fmtCountdown(q.resets_at);
  pill.className = "status-pill";
  stat.textContent = t("online");
}

function renderSecondary(idPct, idBar, idCd, q) {
  const pctEl = document.getElementById(idPct);
  const barEl = document.getElementById(idBar);
  const cdEl  = document.getElementById(idCd);
  if (!q || typeof q.utilization !== "number") {
    pctEl.textContent = "--";
    pctEl.className = "row-pct";
    barEl.style.width = "0%";
    barEl.className = "bar-fill";
    cdEl.textContent = "";
    return;
  }
  const u = Math.min(1, Math.max(0, q.utilization));
  const pct = Math.round(u * 100);
  const cls = tier(u);
  pctEl.textContent = `${pct}%`;
  pctEl.className = `row-pct ${cls}`;
  barEl.style.width = `${pct}%`;
  barEl.className = `bar-fill ${cls}`;
  cdEl.textContent = fmtCountdown(q.resets_at);
}

let _lastSnapshot = null;
function render(snapshot) {
  _lastSnapshot = snapshot;
  if (!snapshot) {
    renderPrimary(null);
    renderSecondary("pct-7d", "bar-7d", "cd-7d", null);
    renderSecondary("pct-7ds","bar-7ds","cd-7ds", null);
    return;
  }
  renderPrimary(snapshot.five_hour);
  renderSecondary("pct-7d",  "bar-7d",  "cd-7d",  snapshot.seven_day);
  renderSecondary("pct-7ds", "bar-7ds", "cd-7ds", snapshot.seven_day_sonnet);
  lastSyncTs = Date.now();
  document.getElementById("last-sync").textContent = fmtAgo(lastSyncTs);
}

document.getElementById("refresh").addEventListener("click", async () => {
  await invoke("refresh_now");
  const snap = await invoke("get_snapshot");
  render(snap);
});

(async () => {
  // 언어 설정 로드
  try {
    const s = await invoke("get_settings");
    lang = s.language || "ko";
  } catch {}
  applyI18n();
  startSyncTicker();

  // 첫 데이터
  const initial = await invoke("get_snapshot");
  render(initial);

  // 이벤트 리스너
  await listen("ccubar:snapshot", e => render(e.payload));
  await listen("ccubar:settings", e => {
    const s = e.payload || {};
    if (s.language && s.language !== lang) {
      lang = s.language;
      applyI18n();
      render(_lastSnapshot); // 카운트다운/% 등도 새 언어로 갱신
    }
  });
})();
