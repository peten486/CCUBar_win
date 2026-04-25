use image::{ImageBuffer, Rgba};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

use crate::state::UsageSnapshot;
use crate::windows_popover::toggle_popover;

/// 32×32 RGBA PNG 바이트: 가로 진행바 아이콘
///  - 배경: 다크 (28,28,30,220)
///  - 외곽선: 1px mid-gray
///  - 진행바: y=10..21, x=2..29 영역, util% 만큼 가로 채움
///  - 색상 tier: <60% 녹색, <85% 주황, ≥85% 빨강
///  - util=None(데이터 없음): 빗금 효과
pub fn render_tray_png(util: Option<f64>) -> Vec<u8> {
    let size: u32 = 32;
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(size, size);

    // 배경
    for px in img.pixels_mut() {
        *px = Rgba([28, 28, 30, 220]);
    }

    // 외곽선
    for x in 0..size {
        img.put_pixel(x, 0, Rgba([180, 180, 185, 200]));
        img.put_pixel(x, size - 1, Rgba([180, 180, 185, 200]));
    }
    for y in 0..size {
        img.put_pixel(0, y, Rgba([180, 180, 185, 200]));
        img.put_pixel(size - 1, y, Rgba([180, 180, 185, 200]));
    }

    // 진행바 트랙 영역 (원본 스펙: y=10..21, x=2..29)
    let track_x0: u32 = 2;
    let track_x1: u32 = 29;
    let track_y0: u32 = 10;
    let track_y1: u32 = 21;
    let track_w = track_x1 - track_x0 + 1; // 28 픽셀

    // 트랙 배경 (어두운 회색)
    for y in track_y0..=track_y1 {
        for x in track_x0..=track_x1 {
            img.put_pixel(x, y, Rgba([55, 55, 60, 200]));
        }
    }

    match util {
        None => {
            // 데이터 없음: 점선 (3픽셀 간격 빗금)
            for y in track_y0..=track_y1 {
                for x in track_x0..=track_x1 {
                    if (x + y) % 4 < 2 {
                        img.put_pixel(x, y, Rgba([120, 120, 130, 200]));
                    }
                }
            }
        }
        Some(u) => {
            let u = u.clamp(0.0, 1.0);
            let fill_w = (track_w as f64 * u).round() as u32;

            let color: Rgba<u8> = if u < 0.60 {
                Rgba([56, 161, 105, 255])   // 녹색
            } else if u < 0.85 {
                Rgba([221, 107, 32, 255])   // 주황
            } else {
                Rgba([197, 48, 48, 255])    // 빨강
            };

            for y in track_y0..=track_y1 {
                for x in track_x0..(track_x0 + fill_w).min(track_x1 + 1) {
                    img.put_pixel(x, y, color);
                }
            }
        }
    }

    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png)
        .expect("PNG 인코딩 실패");
    buf.into_inner()
}

/// 트레이 아이콘과 툴팁을 현재 snapshot으로 갱신.
pub fn update_tray(app: &AppHandle, snapshot: Option<&UsageSnapshot>) {
    let tray = match app.tray_by_id("main") {
        Some(t) => t,
        None => return,
    };

    let (util, tooltip) = match snapshot {
        None => (None, "CCUBar — 데이터 대기 중".to_string()),
        Some(s) => {
            let u = s.five_hour.utilization;
            let pct = (u * 100.0).round() as u32;
            let rem = s.five_hour.remaining_minutes;
            let tip = format!("CCUBar — Session {pct}% ({rem}분 남음)");
            (Some(u), tip)
        }
    };

    let png = render_tray_png(util);
    if let Ok(icon) = Image::from_bytes(&png) {
        let _ = tray.set_icon(Some(icon));
    }
    let _ = tray.set_tooltip(Some(&tooltip));
}

/// 트레이를 최초 빌드. 메뉴 + 이벤트 핸들러 등록.
pub fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let quit_item  = MenuItem::with_id(app, "quit",    "종료",          true, None::<&str>)?;
    let show_item  = MenuItem::with_id(app, "show",    "사용량 보기",    true, None::<&str>)?;
    let refr_item  = MenuItem::with_id(app, "refresh", "새로고침",       true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &refr_item, &quit_item])?;

    let init_png  = render_tray_png(None);
    let init_icon = Image::from_bytes(&init_png)?;

    TrayIconBuilder::with_id("main")
        .icon(init_icon)
        .menu(&menu)
        .tooltip("CCUBar — 시작 중...")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "quit"    => app.exit(0),
            "show"    => { let _ = toggle_popover(app, true); }
            "refresh" => {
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
