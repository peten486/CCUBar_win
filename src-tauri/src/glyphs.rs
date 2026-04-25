// 5×7 픽셀 폰트 (트레이 아이콘 전용)
// 한 글리프 = 5 픽셀 너비, 7 픽셀 높이. 비트값 1=칠함.
// 행 단위 비트맵 (하위 5비트만 사용, 좌→우).

const W: usize = 5;
const H: usize = 7;

pub const GLYPH_SPACING: usize = 1;

fn glyph(c: char) -> Option<[u8; H]> {
    match c {
        '0' => Some([0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110]),
        '1' => Some([0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
        '2' => Some([0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111]),
        '3' => Some([0b11110, 0b00001, 0b00001, 0b00110, 0b00001, 0b00001, 0b11110]),
        '4' => Some([0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010]),
        '5' => Some([0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110]),
        '6' => Some([0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110]),
        '7' => Some([0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000]),
        '8' => Some([0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110]),
        '9' => Some([0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100]),
        '%' => Some([0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b10110, 0b10011]),
        _   => None,
    }
}

/// 주어진 scale에서 문자열의 픽셀 너비 계산.
pub fn text_width(s: &str, scale: usize) -> usize {
    let n = s.chars().count();
    if n == 0 { return 0; }
    n * W * scale + (n - 1) * GLYPH_SPACING * scale
}

pub fn text_height(scale: usize) -> usize { H * scale }

/// img에 (x0, y0)부터 텍스트를 scale배 확대해서 그림.
pub fn draw_text(
    img: &mut image::RgbaImage,
    x0: i32, y0: i32,
    text: &str,
    color: [u8; 4],
    scale: usize,
) {
    let mut cursor_x = x0;
    for ch in text.chars() {
        if let Some(rows) = glyph(ch) {
            for (dy, bits) in rows.iter().enumerate() {
                for dx in 0..W {
                    let on = (bits >> (W - 1 - dx)) & 1 == 1;
                    if !on { continue; }
                    // scale배 확대된 픽셀 블록 그리기
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = cursor_x + (dx * scale + sx) as i32;
                            let py = y0      + (dy * scale + sy) as i32;
                            if px < 0 || py < 0 { continue; }
                            let (px, py) = (px as u32, py as u32);
                            if px < img.width() && py < img.height() {
                                img.put_pixel(px, py, image::Rgba(color));
                            }
                        }
                    }
                }
            }
        }
        cursor_x += ((W + GLYPH_SPACING) * scale) as i32;
    }
}
