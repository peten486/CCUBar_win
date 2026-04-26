// CCUBar — service worker (MV3)
//
// Role: collect the claude.ai sessionKey cookie and forward it to the
// CCUBar tray app at http://127.0.0.1:7823/api/session_key.
//
// Triggers (browser-only):
//   - cookie value change (login / logout / rotation)
//   - hourly keep-alive
//   - manual push from popup
//
// The tray app keeps the key in memory and polls claude.ai itself,
// so quota updates continue even when the browser is closed.

const ALARM_NAME             = "ccubar_keepalive";
const DEFAULT_PUSH_HOURS     = 1;   // 사용자가 options에서 1~24 시간 사이로 변경 가능
const DEFAULT_PORT           = 7823;
const FETCH_TIMEOUT          = 6_000;

async function getPushIntervalMinutes() {
  const { pushIntervalHours = DEFAULT_PUSH_HOURS } =
    await chrome.storage.local.get({ pushIntervalHours: DEFAULT_PUSH_HOURS });
  const h = Math.min(24, Math.max(1, parseInt(pushIntervalHours, 10) || DEFAULT_PUSH_HOURS));
  return h * 60;
}

async function rescheduleAlarm() {
  const periodInMinutes = await getPushIntervalMinutes();
  await chrome.alarms.clear(ALARM_NAME);
  chrome.alarms.create(ALARM_NAME, { periodInMinutes });
}

async function getPort() {
  const { bridgePort } = await chrome.storage.local.get({ bridgePort: DEFAULT_PORT });
  return bridgePort;
}

async function setStatus(patch) {
  await chrome.storage.local.set({ ...patch, lastAttempt: Date.now() });
}

function withTimeout(promise, ms) {
  return Promise.race([
    promise,
    new Promise((_, rej) => setTimeout(() => rej(new Error("timeout")), ms)),
  ]);
}

async function getSessionKey() {
  const cookie = await chrome.cookies.get({ url: "https://claude.ai", name: "sessionKey" });
  return cookie?.value ?? null;
}

async function pushKey(key, port) {
  const r = await withTimeout(
    fetch(`http://127.0.0.1:${port}/api/session_key`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ session_key: key }),
    }),
    FETCH_TIMEOUT
  );
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return r.json();
}

async function clearKey(port) {
  try {
    await withTimeout(
      fetch(`http://127.0.0.1:${port}/api/clear`, { method: "POST" }),
      FETCH_TIMEOUT
    );
  } catch { /* tray not running — fine */ }
}

async function tick() {
  const port = await getPort();
  const key = await getSessionKey();

  if (!key) {
    await setStatus({ status: "no_login", lastError: null, lastKey: null });
    await clearKey(port);
    return;
  }

  try {
    await pushKey(key, port);
    await setStatus({
      status: "ok",
      lastError: null,
      lastKey: key.slice(0, 16),
    });
  } catch (e) {
    await setStatus({
      status: "tray_unreachable",
      lastError: String(e?.message ?? e),
      lastKey: key.slice(0, 16),
    });
  }
}

// 즉시 실행
chrome.runtime.onInstalled.addListener(() => { tick(); });
chrome.runtime.onStartup.addListener(() => { tick(); });

// 사용자 설정값으로 알람 등록 (브라우저 켜진 동안 keep-alive)
rescheduleAlarm();
chrome.alarms.onAlarm.addListener(a => { if (a.name === ALARM_NAME) tick(); });

// options에서 푸시 주기 변경 시 즉시 알람 재등록
chrome.storage.onChanged.addListener((changes, area) => {
  if (area === "local" && changes.pushIntervalHours) {
    rescheduleAlarm();
  }
});

// 쿠키 변경 즉시 반영 (로그인/로그아웃)
chrome.cookies.onChanged.addListener(({ cookie }) => {
  if (cookie?.domain?.includes("claude.ai") && cookie?.name === "sessionKey") {
    tick();
  }
});

// popup에서 수동 push 요청
chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg?.type === "force_tick") {
    tick().then(() => sendResponse({ ok: true }));
    return true;
  }
});
