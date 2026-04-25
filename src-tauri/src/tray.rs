use image::{ImageBuffer, Rgba};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

use crate::glyphs;
use crate::popover::toggle_popover;
use crate::settings::SettingsStore;
use crate::state::UsageSnapshot;

/// 트레이 메뉴 텍스트 (id, lang) → 표시 문자열
pub fn menu_text(id: &str, lang: &str) -> &'static str {
    match (id, lang) {
        ("refresh",  "en") => "Refresh",
        ("refresh",  "ja") => "更新",
        ("refresh",  _)    => "새로고침",
        ("settings", "en") => "Settings...",
        ("settings", "ja") => "設定...",
        ("settings", _)    => "설정...",
        ("quit",     "en") => "Quit",
        ("quit",     "ja") => "終了",
        ("quit",     _)    => "종료",
        _ => "",
    }
}

fn tooltip_waiting(lang: &str) -> &'static str {
    match lang {
        "en" => "CCUBar — waiting for data",
        "ja" => "CCUBar — データ待機中",
        _    => "CCUBar — 데이터 대기 중",
    }
}

fn tooltip_active(lang: &str, pct: u32) -> String {
    match lang {
        "en" => format!("CCUBar — 5-hour session {pct}%"),
        "ja" => format!("CCUBar — 5時間セッション {pct}%"),
        _    => format!("CCUBar — 5시간 세션 {pct}%"),
    }
}

fn tooltip_starting(lang: &str) -> &'static str {
    match lang {
        "en" => "CCUBar — starting…",
        "ja" => "CCUBar — 起動中…",
        _    => "CCUBar — 시작 중...",
    }
}

/// 설정에서 언어 변경 시 트레이 메뉴 새로 생성해 교체.
pub fn update_menu_language(app: &AppHandle, lang: &str) {
    let Some(tray) = app.tray_by_id("main") else { return; };
    let Ok(refr) = MenuItem::with_id(app, "refresh",  menu_text("refresh",  lang), true, None::<&str>) else { return; };
    let Ok(sett) = MenuItem::with_id(app, "settings", menu_text("settings", lang), true, None::<&str>) else { return; };
    let Ok(quit) = MenuItem::with_id(app, "quit",     menu_text("quit",     lang), true, None::<&str>) else { return; };
    if let Ok(menu) = Menu::with_items(app, &[&refr, &sett, &quit]) {
        let _ = tray.set_menu(Some(menu));
    }
}

pub const ICON_SIZE: u32 = 256;

/// 256×256 raw RGBA 픽셀 데이터 반환 — taskbar_icon::apply에 직접 전달용.
/// %TEMP%\ccubar_icon.png 에 PNG 형태로도 dump (디버그/시각 확인).
pub fn render_rgba(util: Option<f64>) -> Vec<u8> {
    let img = render_image(util, ICON_SIZE);
    if let Ok(temp) = std::env::var("TEMP") {
        let mut buf = std::io::Cursor::new(Vec::new());
        if img.write_to(&mut buf, image::ImageFormat::Png).is_ok() {
            let _ = std::fs::write(
                std::path::Path::new(&temp).join("ccubar_icon.png"),
                buf.into_inner(),
            );
        }
    }
    img.into_raw()
}

/// 단일 사이즈 ImageBuffer 렌더링.
/// 디자인: 큰 컬러 글자가 캔버스를 거의 꽉 채움 (배경 투명, 글자에 검정 외곽선)
fn render_image(util: Option<f64>, size: u32) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(size, size);
    for px in img.pixels_mut() { *px = Rgba([0, 0, 0, 0]); }

    let (text, color): (Option<String>, [u8; 4]) = match util {
        None => (None, [180, 180, 185, 255]),
        Some(u) => {
            let u = u.clamp(0.0, 1.0);
            let pct = ((u * 100.0).round() as u32).min(99);
            let color = if u < 0.60 {
                [56, 220, 130, 255]   // 더 밝고 채도 높은 녹색 (어두운 작업표시줄 가독성)
            } else if u < 0.85 {
                [255, 175, 30, 255]   // 주황
            } else {
                [255, 80, 70, 255]    // 빨강
            };
            (Some(format!("{pct}")), color)
        }
    };

    if let Some(text) = text {
        // 글자가 캔버스 ~85%를 채우는 최대 scale
        let n = text.chars().count();
        // 글리프 5×7. 너비 = 11*s (2자리), 5*s (1자리). 높이 = 7*s.
        // 캔버스에서 5px 여백 확보 후 가장 큰 scale.
        let pad: u32 = (size / 12).max(1);
        let avail_w = (size - 2 * pad) as usize;
        let avail_h = (size - 2 * pad) as usize;
        let scale_w = match n {
            1 => avail_w / 5,
            _ => avail_w / 11,
        };
        let scale_h = avail_h / 7;
        let scale = scale_w.min(scale_h).max(1);

        let tw = glyphs::text_width(&text, scale) as i32;
        let th = glyphs::text_height(scale) as i32;
        let x0 = (size as i32 - tw) / 2;
        let y0 = (size as i32 - th) / 2;

        // 검정 외곽선 (진한, 두꺼움) — 어두운 작업표시줄에서 글자가 묻히지 않게
        let outline = [0, 0, 0, 255];
        let outline_thickness: i32 = if size >= 32 { 2 } else { 1 };
        for ox in -outline_thickness..=outline_thickness {
            for oy in -outline_thickness..=outline_thickness {
                if ox == 0 && oy == 0 { continue; }
                glyphs::draw_text(&mut img, x0 + ox, y0 + oy, &text, outline, scale);
            }
        }
        // 본 글자
        glyphs::draw_text(&mut img, x0, y0, &text, color, scale);
        // 가짜 굵게 — 가로 1px 오프셋 추가
        glyphs::draw_text(&mut img, x0 + 1, y0, &text, color, scale);
    } else {
        // 대기: 가운데 점 3개
        let dot = Rgba(color);
        let dot_size = (size / 6).max(3);
        let cy = size / 2 - dot_size / 2;
        let gap = (size / 4).max(4);
        for i in 0..3u32 {
            let cx = size / 4 + i * gap - dot_size / 2;
            for dy in 0..dot_size {
                for dx in 0..dot_size {
                    if cx + dx < size && cy + dy < size {
                        img.put_pixel(cx + dx, cy + dy, dot);
                    }
                }
            }
        }
    }

    img
}


/// 작업표시줄 widget 창 + (있으면) 트레이 아이콘을 현재 snapshot으로 갱신.
/// 작업표시줄: Win32 직접 호출 (taskbar_icon::apply) — Tauri set_icon이 ICON_SMALL만 보내는 한계 회피.
/// 트레이: 트레이 활성 시 Image::from_bytes 경로 (작은 사이즈 OK).
pub fn update_tray(app: &AppHandle, snapshot: Option<&UsageSnapshot>) {
    let lang = {
        let store = app.state::<SettingsStore>();
        let v = store.current.lock().language.clone();
        v
    };
    let (util, tooltip) = match snapshot {
        None => (None, tooltip_waiting(&lang).to_string()),
        Some(s) => {
            let u = s.five_hour.utilization;
            let pct = (u * 100.0).round() as u32;
            (Some(u), tooltip_active(&lang, pct))
        }
    };

    let mut log = String::new();
    log.push_str(&format!("util={util:?} tooltip={tooltip}\n"));

    let rgba = render_rgba(util);

    // 1) widget 창의 작업표시줄 아이콘 — Win32 직접 호출
    #[cfg(windows)]
    if let Some(widget) = app.get_webview_window("widget") {
        match widget.hwnd() {
            Ok(hwnd) => {
                let raw = hwnd.0 as isize;
                unsafe {
                    match crate::taskbar_icon::apply(raw, &rgba, ICON_SIZE as i32, ICON_SIZE as i32)
                    {
                        Ok(_)  => log.push_str("[taskbar_icon] apply OK\n"),
                        Err(e) => log.push_str(&format!("[taskbar_icon] apply ERR: {e}\n")),
                    }
                }
                let _ = widget.set_title(&tooltip);
            }
            Err(e) => log.push_str(&format!("[widget] hwnd ERR: {e}\n")),
        }
    } else {
        log.push_str("[widget] window not found\n");
    }

    // 2) 시스템 트레이 (활성화된 경우만) — 작은 32×32 PNG로 충분
    if let Some(tray) = app.tray_by_id("main") {
        let mut buf = std::io::Cursor::new(Vec::new());
        let small = render_image(util, 32);
        if small.write_to(&mut buf, image::ImageFormat::Png).is_ok() {
            match Image::from_bytes(&buf.into_inner()) {
                Ok(icon) => match tray.set_icon(Some(icon)) {
                    Ok(_)  => log.push_str("[tray] set_icon OK\n"),
                    Err(e) => log.push_str(&format!("[tray] set_icon ERR: {e}\n")),
                },
                Err(e) => log.push_str(&format!("[tray] Image::from_bytes ERR: {e}\n")),
            }
        }
        let _ = tray.set_tooltip(Some(&tooltip));
    } else {
        log.push_str("[tray] disabled (no main tray)\n");
    }

    write_log(&log);
}

fn write_log(log: &str) {
    if let Ok(temp) = std::env::var("TEMP") {
        let _ = std::fs::write(
            std::path::Path::new(&temp).join("ccubar_icon.log"),
            log,
        );
    }
}

/// 트레이를 최초 빌드. 메뉴 + 이벤트 핸들러 등록.
#[allow(dead_code)]
pub fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::Manager;
    let lang = {
        let store = app.state::<SettingsStore>();
        let v = store.current.lock().language.clone();
        v
    };
    let refr_item = MenuItem::with_id(app, "refresh",  menu_text("refresh",  &lang), true, None::<&str>)?;
    let sett_item = MenuItem::with_id(app, "settings", menu_text("settings", &lang), true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit",     menu_text("quit",     &lang), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&refr_item, &sett_item, &quit_item])?;

    let init_image = render_image(None, 32);
    let mut init_buf = std::io::Cursor::new(Vec::new());
    init_image
        .write_to(&mut init_buf, image::ImageFormat::Png)
        .expect("PNG");
    let init_icon = Image::from_bytes(&init_buf.into_inner())?;

    TrayIconBuilder::with_id("main")
        .icon(init_icon)
        .menu(&menu)
        .tooltip(tooltip_starting(&lang))
        .on_menu_event(|app, event| match event.id.as_ref() {
            "quit"     => app.exit(0),
            "settings" => { let _ = crate::settings::open_settings_window(app); }
            "refresh"  => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    crate::usage::poll_once(&app).await;
                });
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event {
                let app = tray.app_handle();
                let _ = toggle_popover(app, false);
            }
        })
        .build(app)?;

    Ok(())
}
