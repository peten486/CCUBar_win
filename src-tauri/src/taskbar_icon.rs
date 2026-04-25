//! Win32 raw API로 작업표시줄 + 타이틀바 + 클래스 아이콘을 모두 한 번에 갱신.
//!
//! Tauri/tao의 set_window_icon은 WM_SETICON ICON_SMALL만 호출하기 때문에
//! Win11에서 작업표시줄 아이콘이 갱신되지 않는 알려진 버그가 있음.
//! 이 모듈은 다음 4-경로로 HICON을 적용한다:
//!   1. WM_SETICON ICON_BIG    — 작업표시줄 + ALT+TAB
//!   2. WM_SETICON ICON_SMALL  — 타이틀바
//!   3. SetClassLongPtrW GCLP_HICON   — shell fallback
//!   4. SetClassLongPtrW GCLP_HICONSM — shell fallback
//! 이전 HICON은 DestroyIcon으로 정리하여 GDI 핸들 누수를 방지.

#![cfg(windows)]

use parking_lot::Mutex;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject, HBITMAP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, SendMessageW, SetClassLongPtrW, GCLP_HICON, GCLP_HICONSM,
    HICON, ICONINFO, ICON_BIG, ICON_SMALL, WM_SETICON,
};

/// 폴링마다 기존 HICON을 정리하기 위해 보관하는 상태 — 전역 1개로 충분.
static PREV_BIG: Mutex<Option<isize>> = Mutex::new(None);
static PREV_SMALL: Mutex<Option<isize>> = Mutex::new(None);

/// RGBA(rgba) → BGRA 변환 후 32-bit DIB 비트맵 + 빈 마스크로 HICON 생성.
unsafe fn hicon_from_rgba(rgba: &[u8], width: i32, height: i32) -> Option<HICON> {
    if rgba.len() < (width * height * 4) as usize {
        return None;
    }
    let mut bgra = rgba.to_vec();
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2); // R↔B
    }

    let color: HBITMAP = CreateBitmap(width, height, 1, 32, Some(bgra.as_ptr() as _));
    if color.is_invalid() {
        return None;
    }
    // 1bpp 빈 마스크 (alpha 채널이 BGRA에 있으니 마스크는 모두 0)
    let mask_stride = ((width + 15) / 16 * 2) as usize; // word-aligned
    let mask_bytes = vec![0u8; mask_stride * height as usize];
    let mask: HBITMAP = CreateBitmap(width, height, 1, 1, Some(mask_bytes.as_ptr() as _));
    if mask.is_invalid() {
        let _ = DeleteObject(color.into());
        return None;
    }

    let info = ICONINFO {
        fIcon: true.into(),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
    let hicon = match CreateIconIndirect(&info) {
        Ok(h) => h,
        Err(_) => HICON::default(),
    };
    let _ = DeleteObject(color.into());
    let _ = DeleteObject(mask.into());

    if hicon.is_invalid() { None } else { Some(hicon) }
}

/// 작업표시줄/타이틀바/클래스 아이콘을 새 RGBA로 갱신.
/// big/small을 같은 비트맵으로 보내도 무방 (256×256 권장).
pub unsafe fn apply(hwnd_raw: isize, rgba: &[u8], width: i32, height: i32) -> Result<(), String> {
    let hwnd = HWND(hwnd_raw as _);
    let hicon =
        hicon_from_rgba(rgba, width, height).ok_or_else(|| "hicon_from_rgba failed".to_string())?;

    // 1) WM_SETICON: 라이브 윈도우 메시지
    let _ = SendMessageW(
        hwnd,
        WM_SETICON,
        Some(WPARAM(ICON_BIG as _)),
        Some(LPARAM(hicon.0 as _)),
    );
    let _ = SendMessageW(
        hwnd,
        WM_SETICON,
        Some(WPARAM(ICON_SMALL as _)),
        Some(LPARAM(hicon.0 as _)),
    );

    // 2) 클래스 아이콘 — shell fallback 경로
    let _ = SetClassLongPtrW(hwnd, GCLP_HICON, hicon.0 as isize);
    let _ = SetClassLongPtrW(hwnd, GCLP_HICONSM, hicon.0 as isize);

    // 3) 이전 HICON 해제 (현재 HICON은 보관 — 다음 사이클에 해제)
    {
        let mut prev_big = PREV_BIG.lock();
        if let Some(h) = prev_big.take() {
            let _ = DestroyIcon(HICON(h as _));
        }
        *prev_big = Some(hicon.0 as isize);
    }
    {
        let mut prev_small = PREV_SMALL.lock();
        if let Some(h) = prev_small.take() {
            // big과 동일한 HICON을 small에도 사용하므로 따로 destroy하지 않음
            // (이미 PREV_BIG에서 같은 핸들 처리)
            let _ = h; // suppress unused
        }
        *prev_small = None;
    }

    Ok(())
}

/// 프로세스 AppUserModelID 설정 — pinned shortcut과 runtime AUMID 일치 보장.
/// 첫 윈도우 생성 전에 호출돼야 효과 있음.
pub unsafe fn set_app_user_model_id(id: &str) -> Result<(), String> {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let h = HSTRING::from(id);
    SetCurrentProcessExplicitAppUserModelID(&h).map_err(|e| e.to_string())
}
