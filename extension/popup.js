// CCUBar — popup script (minimal)
const TRAY_PORT = 7823;

const STATUS_LABEL = {
  ok:               { text: "Connected",            cls: "ok" },
  no_login:         { text: "Sign in at claude.ai", cls: "warn" },
  tray_unreachable: { text: "Tray app not running", cls: "error" },
};

function fmtAgo(ts) {
  if (!ts) return "Never synced";
  const s = Math.floor(Math.max(0, Date.now() - ts) / 1000);
  if (s < 5)   return "Just synced";
  if (s < 60)  return `Synced ${s}s ago`;
  const m = Math.floor(s / 60);
  if (m < 60)  return `Synced ${m}m ago`;
  const h = Math.floor(m / 60);
  if (h < 24)  return `Synced ${h}h ago`;
  const d = Math.floor(h / 24);
  return `Synced ${d}d ago`;
}

async function probeTray() {
  try {
    const r = await fetch(`http://127.0.0.1:${TRAY_PORT}/api/health`, {
      signal: AbortSignal.timeout(1500),
    });
    return r.ok;
  } catch {
    return false;
  }
}

async function load() {
  const data = await chrome.storage.local.get({
    status: null,
    lastAttempt: null,
  });

  // Sync line — the headline
  document.getElementById("sync-line").textContent = fmtAgo(data.lastAttempt);

  // Status text + dot
  const dot     = document.getElementById("dot");
  const statusT = document.getElementById("status-text");

  // If extension thinks it's ok but tray actually unreachable, override.
  let effective = data.status;
  if (effective === "ok") {
    const reachable = await probeTray();
    if (!reachable) effective = "tray_unreachable";
  }

  const info = STATUS_LABEL[effective] ?? { text: "Connecting…", cls: "" };
  dot.className = `dot ${info.cls}`;
  statusT.className = `status-text ${info.cls}`;
  statusT.textContent = info.text;
}

document.getElementById("refresh-btn").addEventListener("click", async () => {
  const btn = document.getElementById("refresh-btn");
  btn.classList.add("spin");
  btn.disabled = true;
  try {
    await chrome.runtime.sendMessage({ type: "force_tick" });
    await load();
  } finally {
    btn.classList.remove("spin");
    btn.disabled = false;
  }
});

document.getElementById("settings-btn").addEventListener("click", () => {
  chrome.runtime.openOptionsPage();
});

document.addEventListener("DOMContentLoaded", load);
