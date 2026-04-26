const { invoke } = window.__TAURI__.core;
const { getCurrentWindow } = window.__TAURI__.window;

const I18N = {
  ko: {
    title:           "CCUBar에 오신 걸 환영합니다",
    lead:            "Claude.ai 사용량을 작업표시줄에서 한눈에 확인하세요.",
    step1_title:     "1. 언어를 선택하세요",
    step2_title:     "2. 어떤 브라우저를 쓰시나요?",
    step2_hint:      "선택한 브라우저에 확장 프로그램을 설치합니다.",
    step3_title:     "3. 컴퓨터 켤 때 자동 실행할까요?",
    autostart_label: "Windows 시작 시 CCUBar 자동 실행",
    next:            "다음",
    install_title:   "확장 프로그램 설치",
    install_lead:    "아래 3단계를 따라 진행해주세요.",
    install_step1_html:
      "<strong>개발자 모드 켜기</strong> — 방금 열린 확장 프로그램 페이지의 우측 상단 토글을 켭니다.",
    install_step2_html:
      "<strong>\"압축 해제된 확장 프로그램 로드\"</strong> 버튼을 누릅니다.",
    install_step3_html:
      "아래 폴더를 선택합니다 — \"폴더 열기\"를 누르면 위치가 탐색기에 표시됩니다.",
    open_folder:     "폴더 열기",
    install_hint:    "문제가 있나요? \"브라우저 다시 열기\" 또는 \"폴더 다시 열기\"를 눌러보세요.",
    reopen_browser:  "브라우저 다시 열기",
    back:            "뒤로",
    finish:          "완료",
    detected:        "감지됨",
    not_installed:   "설치되지 않음",
    detecting:       "감지 중…",
  },
  ja: {
    title:            "CCUBar へようこそ",
    lead:             "Claude.ai の使用量をタスクバーで一目で確認できます。",
    step1_title:      "1. 言語を選択してください",
    step2_title:      "2. どのブラウザを使いますか?",
    step2_hint:       "選んだブラウザに拡張機能をインストールします。",
    step3_title:      "3. PC 起動時に自動実行しますか?",
    autostart_label:  "Windows 起動時に CCUBar を自動実行",
    next:             "次へ",
    install_title:    "拡張機能のインストール",
    install_lead:     "ブラウザで以下の 3 ステップを実行してください。",
    install_step1_html: "<strong>デベロッパーモードを ON</strong> — 拡張機能ページの右上スイッチを ON にします。",
    install_step2_html: "<strong>「パッケージ化されていない拡張機能を読み込む」</strong> をクリック。",
    install_step3_html: "下のフォルダを選択 — 「フォルダを開く」を押すとエクスプローラーで表示されます。",
    open_folder:      "フォルダを開く",
    install_hint:     "うまく行きませんか?「ブラウザを再度開く」または「フォルダを開く」をもう一度試してください。",
    reopen_browser:   "ブラウザを再度開く",
    back:             "戻る",
    finish:           "完了",
    detected:         "インストール済",
    not_installed:    "未インストール",
    detecting:        "検出中…",
  },
  en: {
    title:           "Welcome to CCUBar",
    lead:            "Track your Claude.ai usage right in the taskbar.",
    step1_title:     "1. Pick your language",
    step2_title:     "2. Which browser do you use?",
    step2_hint:      "We'll install the extension into the browser you pick.",
    step3_title:     "3. Launch on Windows startup?",
    autostart_label: "Start CCUBar when Windows boots",
    next:            "Next",
    install_title:   "Install the extension",
    install_lead:    "Follow these three steps in your browser.",
    install_step1_html:
      "<strong>Turn on Developer Mode</strong> — toggle is at the top right of the extensions page.",
    install_step2_html:
      "Click <strong>\"Load unpacked\"</strong>.",
    install_step3_html:
      "Pick this folder — click \"Open folder\" to reveal it in Explorer.",
    open_folder:     "Open folder",
    install_hint:    "Stuck? Try \"Reopen browser\" or \"Open folder\" again.",
    reopen_browser:  "Reopen browser",
    back:            "Back",
    finish:          "Done",
    detected:        "Installed",
    not_installed:   "Not installed",
    detecting:       "Detecting…",
  },
};

let lang = "ko";
let pickedBrowser = null;
let extensionPath = "";

const t = (k) => I18N[lang]?.[k] ?? k;

function applyI18n() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach(el => {
    el.textContent = t(el.getAttribute("data-i18n"));
  });
  // HTML 콘텐츠 (strong 등) 처리
  setHtml(".install-steps li:nth-child(1) .install-text", t("install_step1_html"));
  setHtml(".install-steps li:nth-child(2) .install-text", t("install_step2_html"));
  setHtml(".install-steps li:nth-child(3) .install-text", t("install_step3_html"));
  document.title = t("title");
}

function setHtml(selector, html) {
  const el = document.querySelector(selector);
  if (el) el.innerHTML = html;
}

function selectLang(value) {
  lang = value;
  document.querySelectorAll(".lang-btn").forEach(b => {
    b.classList.toggle("selected", b.dataset.lang === lang);
  });
  applyI18n();
  refreshBrowserStatusLabels();
  updateNextState();
}

function refreshBrowserStatusLabels() {
  document.querySelectorAll(".browser-btn").forEach(btn => {
    const status = btn.querySelector(".browser-status");
    if (btn.classList.contains("detected"))      status.textContent = t("detected");
    else if (btn.classList.contains("missing"))  status.textContent = t("not_installed");
    else                                         status.textContent = t("detecting");
  });
}

function selectBrowser(value) {
  pickedBrowser = value;
  document.querySelectorAll(".browser-btn").forEach(b => {
    b.classList.toggle("selected", b.dataset.browser === pickedBrowser);
  });
  updateNextState();
}

function updateNextState() {
  document.getElementById("btn-next").disabled = !pickedBrowser;
}

async function showSetupPage() {
  document.getElementById("page-install").setAttribute("hidden", "");
  document.getElementById("page-setup").removeAttribute("hidden");
}

async function showInstallPage() {
  document.getElementById("page-setup").setAttribute("hidden", "");
  document.getElementById("page-install").removeAttribute("hidden");

  // 경로 표시
  try {
    extensionPath = await invoke("extension_path");
    document.getElementById("ext-path").textContent = extensionPath;
  } catch (e) {
    document.getElementById("ext-path").textContent = String(e);
  }

  // 첫 진입 시 자동으로 브라우저 + 폴더 열기
  await openBrowserAndFolder();
}

async function openBrowserAndFolder() {
  if (pickedBrowser) {
    try { await invoke("open_browser_extensions", { browser: pickedBrowser }); } catch {}
  }
  if (extensionPath) {
    try { await invoke("reveal_in_explorer", { path: extensionPath }); } catch {}
  }
}

async function persistSettings(extra = {}) {
  const cur = await invoke("get_settings");
  await invoke("set_settings", {
    settings: {
      ...cur,
      language:          lang,
      autostart:         document.getElementById("autostart").checked,
      preferred_browser: pickedBrowser,
      ...extra,
    },
  });
}

document.querySelectorAll(".lang-btn").forEach(b => {
  b.addEventListener("click", () => selectLang(b.dataset.lang));
});
document.querySelectorAll(".browser-btn").forEach(b => {
  b.addEventListener("click", () => {
    if (b.disabled) return;
    selectBrowser(b.dataset.browser);
  });
});

document.getElementById("btn-next").addEventListener("click", async () => {
  await persistSettings();
  await showInstallPage();
});

document.getElementById("back-btn").addEventListener("click", showSetupPage);

document.getElementById("open-folder").addEventListener("click", async () => {
  if (extensionPath) await invoke("reveal_in_explorer", { path: extensionPath });
});
document.getElementById("reopen-browser").addEventListener("click", async () => {
  if (pickedBrowser) await invoke("open_browser_extensions", { browser: pickedBrowser });
});

document.getElementById("btn-finish").addEventListener("click", async () => {
  await persistSettings({ welcome_done: true });
  // 권위 있는 마커 파일 작성 — settings.json 손상 시에도 살아남음
  try { await invoke("mark_welcome_done_cmd"); } catch {}
  await getCurrentWindow().close();
});

(async () => {
  try {
    const cur = await invoke("get_settings");
    lang = cur.language || "ko";
    document.getElementById("autostart").checked = !!cur.autostart;
  } catch {}
  selectLang(lang);

  try {
    const det = await invoke("detect_browsers");
    const apply = (id, ok) => {
      const btn = document.getElementById(id);
      btn.classList.add(ok ? "detected" : "missing");
      btn.disabled = !ok;
    };
    apply("btn-chrome", det.chrome);
    apply("btn-edge",   det.edge);
    refreshBrowserStatusLabels();
    if (det.chrome && !det.edge) selectBrowser("chrome");
    else if (det.edge && !det.chrome) selectBrowser("edge");
  } catch (e) {
    console.error("detect_browsers failed", e);
  }
})();
