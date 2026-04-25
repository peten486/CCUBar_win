// 릴리스 빌드에서 콘솔 창 숨김 (Windows 서브시스템)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    ccubar_lib::run();
}
