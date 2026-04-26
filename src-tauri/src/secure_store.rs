//! DPAPI 기반 sessionKey 디스크 보존.
//!
//! Windows의 `CryptProtectData` / `CryptUnprotectData` 를 사용해 현재 사용자
//! 계정에 묶인 암호화 blob을 `<app_config_dir>/session.bin`에 저장한다.
//! 같은 사용자만 복호화 가능 — 다른 사용자/다른 PC에서는 OS가 거부.

#![cfg(windows)]

use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use windows::core::PWSTR;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB,
};

const FILE: &str = "session.bin";

fn store_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| {
        let _ = std::fs::create_dir_all(&d);
        d.join(FILE)
    })
}

unsafe fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    let mut input = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    CryptProtectData(
        &mut input,
        PWSTR::null(),
        None, // entropy
        None,
        None, // prompt struct
        0,
        &mut output,
    )
    .map_err(|e| format!("CryptProtectData: {e}"))?;

    let blob = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
    let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
    Ok(blob)
}

unsafe fn dpapi_unprotect(blob: &[u8]) -> Result<Vec<u8>, String> {
    let mut input = CRYPT_INTEGER_BLOB {
        cbData: blob.len() as u32,
        pbData: blob.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();

    CryptUnprotectData(
        &mut input,
        None, // out description
        None, // entropy
        None,
        None,
        0,
        &mut output,
    )
    .map_err(|e| format!("CryptUnprotectData: {e}"))?;

    let plain = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
    let _ = LocalFree(Some(HLOCAL(output.pbData as *mut _)));
    Ok(plain)
}

pub fn save(app: &AppHandle, key: &str) {
    let Some(path) = store_path(app) else { return; };
    let plain = key.as_bytes();
    let blob = match unsafe { dpapi_protect(plain) } {
        Ok(b) => b,
        Err(e) => {
            log_error(&format!("[secure_store] protect failed: {e}"));
            return;
        }
    };
    if let Err(e) = std::fs::write(&path, &blob) {
        log_error(&format!("[secure_store] write {} failed: {e}", path.display()));
    }
}

pub fn load(app: &AppHandle) -> Option<String> {
    let path = store_path(app)?;
    let blob = std::fs::read(&path).ok()?;
    if blob.is_empty() {
        return None;
    }
    match unsafe { dpapi_unprotect(&blob) } {
        Ok(plain) => match String::from_utf8(plain) {
            Ok(s) if !s.is_empty() => Some(s),
            _ => {
                log_error("[secure_store] decrypted utf8 invalid; deleting");
                let _ = std::fs::remove_file(&path);
                None
            }
        },
        Err(e) => {
            log_error(&format!("[secure_store] unprotect failed: {e}; deleting"));
            let _ = std::fs::remove_file(&path);
            None
        }
    }
}

pub fn delete(app: &AppHandle) {
    if let Some(path) = store_path(app) {
        let _ = std::fs::remove_file(&path);
    }
}

fn log_error(msg: &str) {
    if let Ok(temp) = std::env::var("TEMP") {
        use std::io::Write;
        let path = std::path::Path::new(&temp).join("ccubar_icon.log");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(f, "{msg}");
        }
    }
}
