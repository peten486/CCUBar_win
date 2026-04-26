const DEFAULT_PORT = 7823;

const I18N = {
  ko: {
    title:        "CCUBar 설정",
    subtitle:     "확장 프로그램과 데스크톱 트레이 앱 사이의 연결입니다.",
    general:      "일반",
    language:     "언어",
    connection:   "연결",
    port:         "트레이 앱 포트",
    port_hint:    "기본값 7823. 다른 로컬 앱이 이 포트를 쓰는 경우에만 변경하세요.",
    push_interval:"쿠키 푸시 주기 (시간)",
    push_hint:    "확장이 sessionKey 쿠키를 트레이 앱에 보내는 주기. 기본값 1시간 (1~24).",
    save:         "저장",
    saved:        "저장됨",
    version:      "확장 버전",
    last_attempt: "마지막 시도",
    last_error:   "최근 오류",
    none:         "없음",
    sec_ago:      "초 전",
    min_ago:      "분 전",
    hour_ago:     "시간 전",
    day_ago:      "일 전",
  },
  ja: {
    title:        "CCUBar 設定",
    subtitle:     "拡張機能とデスクトップトレイアプリの接続です。",
    general:      "一般",
    language:     "言語",
    connection:   "接続",
    port:         "トレイアプリのポート",
    port_hint:    "デフォルト 7823。他のローカルアプリがこのポートを使う場合のみ変更してください。",
    push_interval:"クッキープッシュ間隔 (時間)",
    push_hint:    "拡張機能が sessionKey をトレイアプリに送る頻度。デフォルト 1 時間 (1〜24)。",
    save:         "保存",
    saved:        "保存しました",
    version:      "拡張機能バージョン",
    last_attempt: "最終試行",
    last_error:   "最近のエラー",
    none:         "なし",
    sec_ago:      "秒前",
    min_ago:      "分前",
    hour_ago:     "時間前",
    day_ago:      "日前",
  },
  en: {
    title:        "CCUBar Settings",
    subtitle:     "Connection between this extension and the desktop tray app.",
    general:      "General",
    language:     "Language",
    connection:   "Connection",
    port:         "Tray app port",
    port_hint:    "Default 7823. Change only if another local app already uses this port.",
    push_interval:"Cookie push interval (hours)",
    push_hint:    "How often the extension forwards the latest sessionKey to the tray app. Default 1 hour (1–24).",
    save:         "Save",
    saved:        "Saved",
    version:      "Extension version",
    last_attempt: "Last attempt",
    last_error:   "Last error",
    none:         "none",
    sec_ago:      "s ago",
    min_ago:      "m ago",
    hour_ago:     "h ago",
    day_ago:      "d ago",
  },
};

let currentLang = "ko";
const t = (k) => I18N[currentLang]?.[k] ?? k;

function applyI18n() {
  document.documentElement.lang = currentLang;
  document.querySelectorAll("[data-i18n]").forEach(el => {
    el.textContent = t(el.getAttribute("data-i18n"));
  });
  document.title = t("title");
}

function fmtAgo(ts) {
  if (!ts) return "—";
  const s = Math.floor(Math.max(0, Date.now() - ts) / 1000);
  if (s < 60) return `${s}${t("sec_ago")}`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}${t("min_ago")}`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}${t("hour_ago")}`;
  return `${Math.floor(h / 24)}${t("day_ago")}`;
}

async function load() {
  const data = await chrome.storage.local.get({
    bridgePort:        DEFAULT_PORT,
    pushIntervalHours: 1,
    lastAttempt:       null,
    lastError:         null,
    language:          "ko",
  });

  currentLang = data.language;
  document.getElementById("language").value = currentLang;
  applyI18n();

  document.getElementById("port").value = data.bridgePort;
  document.getElementById("push-hours").value = data.pushIntervalHours;
  document.getElementById("version").textContent = chrome.runtime.getManifest().version;
  document.getElementById("last-attempt").textContent = fmtAgo(data.lastAttempt);

  const errEl = document.getElementById("last-error");
  if (data.lastError) {
    errEl.textContent = data.lastError;
    errEl.classList.remove("dim");
  } else {
    errEl.textContent = t("none");
    errEl.classList.add("dim");
  }
}

document.getElementById("language").addEventListener("change", async (e) => {
  await chrome.storage.local.set({ language: e.target.value });
  await load();
});

document.getElementById("save").addEventListener("click", async () => {
  const port  = parseInt(document.getElementById("port").value, 10);
  const hours = parseInt(document.getElementById("push-hours").value, 10);
  if (!(port  >= 1024 && port  <= 65535)) return;
  const safeHours = Math.min(24, Math.max(1, Number.isFinite(hours) ? hours : 1));

  await chrome.storage.local.set({
    bridgePort: port,
    pushIntervalHours: safeHours,
  });

  const msg = document.getElementById("saved");
  msg.hidden = false;
  setTimeout(() => { msg.hidden = true; }, 1500);
});

document.addEventListener("DOMContentLoaded", load);
