# CCUBar for Windows

> Live Claude.ai usage in your Windows taskbar — 5-hour session, 7-day weekly, 7-day Sonnet.

![CCUBar hero](docs/screenshots/hero.png)

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4)
![Tauri v2](https://img.shields.io/badge/Tauri-v2-24c8db)
![Chrome / Edge](https://img.shields.io/badge/Chrome%20%7C%20Edge-MV3-4285f4)

CCUBar is a Windows port of [@peten486](https://github.com/peten486)'s [macOS CCUBar](https://github.com/peten486/CCUBar). It puts your live Claude.ai usage right in the taskbar, so you can glance at it without opening the browser.

---

## Features

- **Live percentage on the taskbar app icon** — color-coded green / orange / red, updated on a configurable interval
- **macOS-style popover** with all three quotas, progress bars, and reset countdowns
- **System-tray icon** mirroring the taskbar (right-click for Refresh / Settings / Quit)
- **Auto-start at Windows boot** (toggleable)
- **Configurable polling interval** — 10 s to 60 min, applied with an explicit *Apply* button in Settings
- **Configurable cookie push interval** in the browser extension — 1 to 24 hours
- **Survives Windows reboot** — sessionKey stays available via Win32 DPAPI (encrypted to your Windows user account)
- **Threshold notifications** at 75% and 90% of your 5-hour session
- **Multi-language UI** — Korean, English, Japanese (live switching across tray menu, popover, widget, settings)
- **One-click NSIS installer** with the browser extension bundled inside
- **Per-user install** (no admin required); session key only on disk in DPAPI-encrypted form

---

## Screenshots

| Taskbar icon | Popover | Settings |
|:---:|:---:|:---:|
| ![taskbar](docs/screenshots/taskbar.png) | ![popover](docs/screenshots/popover.png) | ![settings](docs/screenshots/settings.png) |

---

## Requirements

- Windows 10 (1903 or later) or Windows 11
- Google Chrome **or** Microsoft Edge (signed in to claude.ai)

---

## Quick Install (end users)

1. Download `CCUBar_x.y.z_x64-setup.exe` from the [Releases page](https://github.com/peten486/CCUBar-win/releases).
2. Run the installer (per-user, no admin prompt).
3. On first launch, the **Welcome wizard** appears:
   - Pick a language
   - Pick a browser (auto-detected)
   - Toggle "Launch at Windows startup"
   - Click **Next**
4. Your browser opens automatically to `chrome://extensions` (or `edge://extensions`):
   - Toggle **Developer mode** (top right)
   - Click **Load unpacked**
   - Select the folder shown in the wizard (also opened in Explorer for you)
5. Within ~1 minute the taskbar app icon shows your usage percentage.

> Tip — pin the CCUBar icon to your taskbar (right-click → "Pin to taskbar") so it survives quitting and restarting.

---

## Architecture

```
┌────────────────────┐                           ┌──────────────────────────────┐
│  Browser (MV3)     │                           │  CCUBar.exe (Tauri v2 + axum)│
│  ───────────────   │  POST /api/session_key    │  ────────────────────────    │
│  reads sessionKey  │ ────────────────────────▶ │  127.0.0.1:7823              │
│  cookie hourly     │                           │                              │
└────────────────────┘                           │  every 60s ▼                 │
                                                 │  reqwest with sessionKey     │
                                                 │  ▼                           │
                                                 │  https://claude.ai/api/...   │
                                                 │  ◀── usage JSON              │
                                                 │                              │
                                                 │  ▶ Win32 SetIcon: taskbar    │
                                                 │  ▶ system-tray icon          │
                                                 │  ▶ widget popover            │
                                                 │  ▶ threshold notifications   │
                                                 └──────────────────────────────┘
```

Three loosely-coupled processes:

- **Browser extension (MV3)** — only reads the `sessionKey` cookie and POSTs it to the local tray app on `127.0.0.1:7823`. Triggers: cookie change, hourly alarm, manual push.
- **Tray app (Tauri v2 + axum)** — receives the session key, polls `claude.ai/api/organizations/{id}/usage` every 60 s with `reqwest`, then updates the taskbar icon, system tray icon, widget window, and emits desktop notifications when thresholds are crossed.
- **claude.ai** — origin of the usage data.

The tray app's HTTP server binds `127.0.0.1` only — it's never reachable from outside the machine.

---

## Why a separate Win32 path for the taskbar icon?

Tauri's `WebviewWindow::set_icon()` only sends `WM_SETICON ICON_SMALL`. On **Windows 11** that updates the title bar and ALT+TAB list but [does not propagate to the taskbar button](https://learn.microsoft.com/en-us/answers/questions/712281/wm-seticon-does-not-update-taskbar-icon-in-windows). CCUBar works around this by:

1. Rendering a 256×256 RGBA bitmap each minute (large enough to bypass Win11's small-icon size threshold)
2. Calling `SendMessageW(WM_SETICON, ICON_BIG, hicon)` *and* `ICON_SMALL`
3. Calling `SetClassLongPtrW(GCLP_HICON, hicon)` *and* `GCLP_HICONSM` as a shell fallback
4. Setting a unique per-process `AppUserModelID` so Windows can't bind the running window to the static shortcut icon
5. `DestroyIcon`-ing the previous HICON each cycle to avoid GDI handle leaks

See [`src-tauri/src/taskbar_icon.rs`](src-tauri/src/taskbar_icon.rs) for the implementation.

---

## Build from source (developers)

### Prerequisites

- **Rust** stable (`rustup`) with the `x86_64-pc-windows-msvc` target
- **Tauri CLI v2**:
  ```powershell
  cargo install tauri-cli --version "^2.0" --locked
  ```
- **Visual Studio 2022 Build Tools** with the C++ workload
- **Python 3.10+** (only for `scripts/gen_bundle_icon.py`, which regenerates `src-tauri/icons/icon.ico`; not required for normal builds)

No Node.js — the frontend is hand-written vanilla HTML/CSS/JS.

### Build

```powershell
# Hot-reload development build
cd src-tauri
cargo tauri dev

# Release build → NSIS installer
cargo tauri build
# → src-tauri/target/release/bundle/nsis/CCUBar_x.y.z_x64-setup.exe
```

### Repository layout

```
.
├── src-tauri/              Tauri v2 backend (Rust)
│   ├── src/
│   │   ├── lib.rs          Tauri Builder, AppUserModelID, setup hooks
│   │   ├── server.rs       axum HTTP server (POST /api/session_key, etc.)
│   │   ├── usage.rs        claude.ai polling + threshold notifications
│   │   ├── taskbar_icon.rs raw Win32 HICON updater (the Win11 workaround)
│   │   ├── tray.rs         system-tray icon + window-icon dispatch
│   │   ├── popover.rs      popover position / show / hide
│   │   ├── settings.rs     Settings struct, JSON persistence, welcome window
│   │   ├── glyphs.rs       5×7 bitmap font for tiny icon digits
│   │   ├── state.rs        AppState + UsageSnapshot
│   │   └── commands.rs     Tauri commands exposed to JS
│   ├── tauri.conf.json
│   ├── capabilities/
│   └── icons/              Bundled .ico for installer + default window icon
├── src/                    Frontend HTML/CSS/JS
│   ├── widget.html         Taskbar widget (the macOS-style popover)
│   ├── popover.html        Tray click popover (legacy, smaller)
│   ├── settings.html       Settings window
│   └── welcome.html        First-run wizard
├── extension/              Chrome/Edge MV3 extension
│   ├── manifest.json
│   ├── background.js       Service worker — pushes sessionKey
│   ├── popup.html/css/js   Browser-action popup (status only)
│   └── options.html/css/js Browser options page
├── scripts/                Python helpers
│   └── gen_bundle_icon.py
└── docs/screenshots/       README images (placeholder folder)
```

### HTTP API (local only, `127.0.0.1:7823`)

| Method | Path                | Purpose                                   |
|--------|---------------------|-------------------------------------------|
| GET    | `/api/health`       | `{"ok":true,"has_key":...,"has_data":...}` |
| GET    | `/api/snapshot`     | Latest `UsageSnapshot` JSON or `null`     |
| POST   | `/api/session_key`  | `{"session_key":"..."}` from extension    |
| POST   | `/api/clear`        | Clear stored key (e.g., on sign-out)      |

---

## Configuration

### Tray app — Settings... → General
| Field | Range | Default |
|---|---|---|
| Language | Korean / English / Japanese | follows OS locale |
| Launch at Windows startup | on / off | on |
| Poll interval | 10 s – 60 min (sec/min toggle) | 60 s |
| Notify at 75% / 90% of 5-hour session | on / off | on |

Click **Apply** at the bottom right to save changes — they take effect on the next polling tick.

### Browser extension — Options
| Field | Range | Default |
|---|---|---|
| Tray app port | 1024 – 65535 | 7823 |
| Cookie push interval | 1 – 24 hours | 1 hour |
| Language | Korean / English / Japanese | Korean |

### Storage
| Path | Contents |
|---|---|
| `%APPDATA%\xyz.peten.ccubar-app\settings.json` | All tray-app settings (atomically written, with `.bak` backup) |
| `%APPDATA%\xyz.peten.ccubar-app\session.bin` | DPAPI-encrypted sessionKey (user-account-bound) |
| `%APPDATA%\xyz.peten.ccubar-app\.welcome_done` | Onboarding-complete marker |

---

## Security

- `sessionKey` is held only in the tray app's memory — **never written to disk**
- The HTTP server binds **`127.0.0.1` only** (no external access)
- The browser extension requires only `cookies`, `alarms`, `storage`, and `host_permissions` for `claude.ai` and `127.0.0.1`
- No telemetry, no analytics, no network calls outside of `claude.ai`

---

## Troubleshooting

- **Taskbar icon shows a static gauge / dash, not a number**
  Uninstall + reinstall — Windows 11 occasionally caches the old icon by `AppUserModelID`; reinstalling resets the cache.

- **Chrome/Edge says `Could not load icon 'icons/icon16.png'`**
  You picked the wrong folder when loading the extension. Use the path shown in the Welcome wizard (or run the wizard again from the tray menu's **Settings**).

- **Tray app says `waiting…` forever**
  Open the extension popup and click the refresh icon. If the tray app log at `%TEMP%\ccubar_icon.log` shows `[taskbar_icon] apply OK` but no usage data appears, the session key is missing — re-visit claude.ai to refresh it.

- **`[poll] org: HTTP 401`** in the log
  The session expired. Visit claude.ai in your browser; the extension will push the new key on the next cookie change.

---

## Credits

- macOS original — [@peten486](https://github.com/peten486) / [CCUBar](https://github.com/peten486/CCUBar)
- Windows port — [@peten486](https://github.com/peten486)
- Built on [Tauri](https://tauri.app), [axum](https://github.com/tokio-rs/axum), [reqwest](https://github.com/seanmonstar/reqwest), [image-rs](https://github.com/image-rs/image), [parking_lot](https://github.com/Amanieu/parking_lot), and [windows-rs](https://github.com/microsoft/windows-rs)

---

## License

[MIT](LICENSE)
