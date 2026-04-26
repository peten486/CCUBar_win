const { invoke } = window.__TAURI__.core;

const I18N = {
  ko: {
    title:        "설정",
    subtitle:     "트레이 앱과 브라우저 확장 사이의 연결 정보입니다.",
    general:      "일반",
    language:     "언어",
    autostart:    "Windows 시작 시 자동 실행",
    poll_interval:"폴링 주기",
    unit_sec:     "초",
    unit_min:     "분",
    apply:        "적용",
    dirty_msg:    "변경됨 — 적용 버튼을 눌러주세요",
    saved_msg:    "저장됨",
    connection:   "연결",
    port:         "로컬 HTTP 포트",
    key_received: "세션 키 수신",
    usage_data:   "사용량 데이터",
    last_poll:    "마지막 폴링",
    last_error:   "최근 오류",
    notifications:"알림",
    notify_75:    "5시간 세션 75% 도달 시 알림",
    notify_90:    "5시간 세션 90% 도달 시 알림",
    version:      "버전",
    extension:    "브라우저 확장",
    extension_hint: "Chrome 또는 Edge에서 확장 프로그램을 로드해야 사용량 데이터를 받을 수 있습니다.",
    step_1:       "아래 \"Chrome/Edge 열기\" 버튼을 눌러 확장 프로그램 페이지로 이동합니다.",
    step_2:       "우측 상단의 \"개발자 모드\"를 켭니다.",
    step_3:       "\"압축 해제된 확장 프로그램 로드\"를 누르고 아래 경로의 폴더를 선택합니다.",
    reveal:       "폴더 열기",
    open_chrome:  "Chrome 열기",
    open_edge:    "Edge 열기",
    received:     "수신됨",
    waiting:      "대기 중",
    live:         "live",
    just_now:     "방금",
    sec_ago:      "초 전",
    min_ago:      "분 전",
    hour_ago:     "시간 전",
    day_ago:      "일 전",
  },
  ja: {
    title:           "設定",
    subtitle:        "トレイアプリとブラウザ拡張機能の接続情報です。",
    general:         "一般",
    language:        "言語",
    autostart:       "Windows 起動時に自動実行",
    poll_interval:   "ポーリング間隔",
    unit_sec:        "秒",
    unit_min:        "分",
    apply:           "適用",
    dirty_msg:       "変更あり — 適用ボタンを押してください",
    saved_msg:       "保存しました",
    connection:      "接続",
    port:            "ローカル HTTP ポート",
    key_received:    "セッションキー受信",
    usage_data:      "使用量データ",
    last_poll:       "最終ポーリング",
    last_error:      "最近のエラー",
    notifications:   "通知",
    notify_75:       "5時間セッションが 75% 到達時に通知",
    notify_90:       "5時間セッションが 90% 到達時に通知",
    version:         "バージョン",
    extension:       "ブラウザ拡張機能",
    extension_hint:  "Chrome または Edge に拡張機能をロードする必要があります。",
    step_1:          "下の「Chrome / Edge を開く」ボタンを押して拡張機能ページへ移動します。",
    step_2:          "右上の「デベロッパーモード」をオンにします。",
    step_3:          "「パッケージ化されていない拡張機能を読み込む」を押し、下のフォルダを選択します。",
    reveal:          "フォルダを開く",
    open_chrome:     "Chrome を開く",
    open_edge:       "Edge を開く",
    received:        "受信済み",
    waiting:         "待機中",
    live:            "live",
    just_now:        "たった今",
    sec_ago:         "秒前",
    min_ago:         "分前",
    hour_ago:        "時間前",
    day_ago:         "日前",
  },
  en: {
    title:        "Settings",
    subtitle:     "Connection info between the tray app and the browser extension.",
    general:      "General",
    language:     "Language",
    autostart:    "Launch at Windows startup",
    poll_interval:"Poll interval",
    unit_sec:     "sec",
    unit_min:     "min",
    apply:        "Apply",
    dirty_msg:    "Unsaved — click Apply",
    saved_msg:    "Saved",
    connection:   "Connection",
    port:         "Local HTTP port",
    key_received: "Session key",
    usage_data:   "Usage data",
    last_poll:    "Last poll",
    last_error:   "Last error",
    notifications:"Notifications",
    notify_75:    "Notify at 75% of 5-hour session",
    notify_90:    "Notify at 90% of 5-hour session",
    version:      "Version",
    extension:    "Browser extension",
    extension_hint: "Load the extension in Chrome or Edge to start receiving usage data.",
    step_1:       "Click \"Open Chrome / Edge\" below to open the extensions page.",
    step_2:       "Turn on \"Developer mode\" at the top right.",
    step_3:       "Click \"Load unpacked\" and select the folder shown below.",
    reveal:       "Open folder",
    open_chrome:  "Open Chrome",
    open_edge:    "Open Edge",
    received:     "received",
    waiting:      "waiting",
    live:         "live",
    just_now:     "just now",
    sec_ago:      "s ago",
    min_ago:      "m ago",
    hour_ago:     "h ago",
    day_ago:      "d ago",
  },
};

let currentLang = "ko";

function t(key) { return I18N[currentLang]?.[key] ?? key; }

function applyI18n() {
  document.documentElement.lang = currentLang;
  document.querySelectorAll("[data-i18n]").forEach(el => {
    el.textContent = t(el.getAttribute("data-i18n"));
  });
  document.querySelectorAll("[data-i18n-opt]").forEach(el => {
    el.textContent = t(el.getAttribute("data-i18n-opt"));
  });
  document.title = `CCUBar — ${t("title")}`;
}

function fmtAgo(ms) {
  if (!ms) return "—";
  const s = Math.floor(Math.max(0, Date.now() - ms) / 1000);
  if (s < 5) return t("just_now");
  if (s < 60) return `${s}${t("sec_ago")}`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}${t("min_ago")}`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}${t("hour_ago")}`;
  return `${Math.floor(h / 24)}${t("day_ago")}`;
}

async function loadInfo() {
  const info = await invoke("get_runtime_info");
  document.getElementById("port").textContent = `127.0.0.1:${info.server_port}`;
  document.getElementById("version").textContent = `v${info.version}`;

  const hasKey = document.getElementById("has-key");
  hasKey.textContent = info.has_key ? t("received") : t("waiting");
  hasKey.className   = `row-value ${info.has_key ? "ok" : ""}`;

  const hasData = document.getElementById("has-data");
  hasData.textContent = info.has_data ? t("live") : t("waiting");
  hasData.className   = `row-value ${info.has_data ? "ok" : ""}`;

  document.getElementById("last-poll").textContent = fmtAgo(info.last_poll_at_ms);

  const errRow = document.getElementById("error-row");
  if (info.last_error) {
    document.getElementById("last-error").textContent = info.last_error;
    errRow.removeAttribute("hidden");
  } else {
    errRow.setAttribute("hidden", "");
  }
}

async function loadSettings() {
  const s = await invoke("get_settings");
  currentLang = s.language ?? "ko";
  document.getElementById("language").value  = currentLang;
  document.getElementById("autostart").checked = !!s.autostart;
  document.getElementById("notify-75").checked = s.notify_at_75;
  document.getElementById("notify-90").checked = s.notify_at_90;

  // 폴링 주기: 초 단위 저장값을 보고 분으로 표시할지 결정 (60의 배수면 분 단위 UI)
  const secs = s.poll_interval_secs ?? 60;
  if (secs >= 60 && secs % 60 === 0) {
    document.getElementById("poll-value").value = secs / 60;
    document.getElementById("poll-unit").value = "min";
  } else {
    document.getElementById("poll-value").value = secs;
    document.getElementById("poll-unit").value = "sec";
  }
  applyI18n();
}

function readPollIntervalSecs() {
  const v = parseInt(document.getElementById("poll-value").value, 10);
  if (!Number.isFinite(v) || v < 1) return 60;
  const unit = document.getElementById("poll-unit").value;
  const secs = unit === "min" ? v * 60 : v;
  return Math.max(10, Math.min(3600, secs));
}

async function persist() {
  const settings = {
    language:           document.getElementById("language").value,
    autostart:          document.getElementById("autostart").checked,
    poll_interval_secs: readPollIntervalSecs(),
    notify_at_75:       document.getElementById("notify-75").checked,
    notify_at_90:       document.getElementById("notify-90").checked,
  };
  currentLang = settings.language;
  applyI18n();
  await invoke("set_settings", { settings });
  await loadInfo();
}

// 변경 감지 → 적용 버튼 활성화 (자동 저장 안 함)
function markDirty() {
  const status = document.getElementById("apply-status");
  status.textContent = t("dirty_msg");
  status.className = "apply-status dirty";
  document.getElementById("apply-btn").disabled = false;
}
function markClean() {
  const status = document.getElementById("apply-status");
  status.textContent = t("saved_msg");
  status.className = "apply-status saved";
  document.getElementById("apply-btn").disabled = true;
  setTimeout(() => {
    if (status.classList.contains("saved")) {
      status.style.opacity = "0";
      status.style.transition = "opacity 0.5s";
    }
  }, 1500);
}

["language", "autostart", "notify-75", "notify-90", "poll-value", "poll-unit"].forEach(id => {
  const el = document.getElementById(id);
  el.addEventListener("change", () => {
    el.dataset.changed = "1";
    markDirty();
  });
  el.addEventListener("input", () => {
    el.dataset.changed = "1";
    markDirty();
  });
});

document.getElementById("apply-btn").addEventListener("click", async () => {
  const btn = document.getElementById("apply-btn");
  btn.disabled = true;
  const status = document.getElementById("apply-status");
  status.style.transition = "";
  status.style.opacity = "";
  await persist();
  markClean();
});

let extensionPath = "";

async function loadExtensionPath() {
  try {
    extensionPath = await invoke("extension_path");
    document.getElementById("ext-path").textContent = extensionPath;
  } catch (e) {
    document.getElementById("ext-path").textContent = String(e);
  }
}

document.getElementById("reveal-ext").addEventListener("click", async () => {
  if (extensionPath) await invoke("reveal_in_explorer", { path: extensionPath });
});
document.getElementById("open-chrome").addEventListener("click", async () => {
  await invoke("open_browser_extensions", { browser: "chrome" });
});
document.getElementById("open-edge").addEventListener("click", async () => {
  await invoke("open_browser_extensions", { browser: "edge" });
});

document.addEventListener("DOMContentLoaded", async () => {
  await loadSettings();
  await loadInfo();
  await loadExtensionPath();
  setInterval(loadInfo, 5000);
});
