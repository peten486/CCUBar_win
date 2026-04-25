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

const ALARM_NAME    = "ccubar_keepalive";
const ALARM_PERIOD  = 60; // minutes — hourly keep-alive (browser-only)
const DEFAULT_PORT  = 7823;
const FETCH_TIMEOUT = 6_000;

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

// 30분마다 keep-alive push (브라우저 켜진 동안 키 갱신)
chrome.alarms.create(ALARM_NAME, { periodInMinutes: ALARM_PERIOD });
chrome.alarms.onAlarm.addListener(a => { if (a.name === ALARM_NAME) tick(); });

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
