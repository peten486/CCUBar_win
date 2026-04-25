// CCUBar — background service worker (Manifest V3)
//
// 역할: claude.ai sessionKey 쿠키를 읽어 Native Messaging을 통해
//       ccubar_nmhost.exe → Flask bridge에 전달한다.
//
// 주의: MV3 service worker는 30초 비활성 시 종료될 수 있다.
//       setInterval 대신 chrome.alarms를 사용해야 한다.

const NM_HOST      = "xyz.peten.ccubar";
const ALARM_NAME   = "ccubar_push";
const ALARM_PERIOD = 5; // 분
const DEFAULT_PORT = 7823;
const NM_TIMEOUT_MS = 5_000;

// ---- 유틸 ----

async function getBridgePort() {
  const { bridgePort } = await chrome.storage.local.get({ bridgePort: DEFAULT_PORT });
  return bridgePort;
}

async function getSessionKey() {
  const cookie = await chrome.cookies.get({
    url: "https://claude.ai",
    name: "sessionKey",
  });
  return cookie?.value ?? null;
}

async function pushKeyViaNM(sessionKey, port) {
  return new Promise((resolve) => {
    let settled = false;

    const conn = chrome.runtime.connectNative(NM_HOST);

    const timer = setTimeout(() => {
      if (!settled) {
        settled = true;
        conn.disconnect();
        resolve(false);
      }
    }, NM_TIMEOUT_MS);

    conn.onMessage.addListener((msg) => {
      if (!settled) {
        settled = true;
        clearTimeout(timer);
        conn.disconnect();
        resolve(msg?.ok === true);
      }
    });

    conn.onDisconnect.addListener(() => {
      if (!settled) {
        settled = true;
        clearTimeout(timer);
        resolve(false);
      }
    });

    conn.postMessage({ type: "push_session_key", session_key: sessionKey, port });
  });
}

// ---- 메인 tick ----

async function tick() {
  const sessionKey = await getSessionKey();
  if (!sessionKey) {
    await chrome.storage.local.set({
      lastStatus: "no_cookie",
      lastAttempt: Date.now(),
    });
    return;
  }

  const port = await getBridgePort();
  const ok = await pushKeyViaNM(sessionKey, port);

  await chrome.storage.local.set({
    lastStatus: ok ? "ok" : "nm_failed",
    lastKey: sessionKey.slice(0, 16),
    lastAttempt: Date.now(),
    bridgePort: port,
  });
}

// ---- 이벤트 등록 ----

// 설치/시작 시 즉시 push
chrome.runtime.onInstalled.addListener(tick);
chrome.runtime.onStartup.addListener(tick);

// 5분 주기 알람
chrome.alarms.create(ALARM_NAME, { periodInMinutes: ALARM_PERIOD });
chrome.alarms.onAlarm.addListener((alarm) => {
  if (alarm.name === ALARM_NAME) tick();
});

// claude.ai 방문 감지 (로그인 직후 즉시 push)
chrome.webNavigation.onCompleted.addListener(
  () => tick(),
  { url: [{ hostEquals: "claude.ai" }, { hostSuffix: ".claude.ai" }] }
);

// popup에서 수동 push 요청
chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  if (msg?.type === "force_push") {
    tick().then(() => sendResponse({ ok: true }));
    return true; // 비동기 응답 허용
  }
});
