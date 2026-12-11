//! 程序化生成托盘/窗口图标，避免在仓库里塞二进制资源。
//!
//! 4 套内置图标包只改配色，形状一致：一根内存条 + 高光。32×32 与 64×64 均可渲染。

/// 图标包配色（RGB）：芯片主体、芯片暗部、金手指。
const PALETTES: [[(u8, u8, u8); 3]; 4] = [
    [(58, 158, 96), (34, 104, 62), (222, 180, 74)],
    [(54, 118, 196), (32, 74, 132), (222, 180, 74)],
    [(210, 120, 48), (150, 78, 26), (226, 196, 110)],
    [(120, 128, 140), (74, 82, 94), (198, 204, 214)],
];

/// 渲染 RGBA 像素（左上到右下逐行）。
pub fn rgba(pack: u8, size: u32) -> Vec<u8> {
    let palette = PALETTES[(pack as usize) % PALETTES.len()];
    let mut pixels = vec![0u8; (size * size * 4) as usize];

    let margin_x = (size as f32 * 0.10) as i32;
    let margin_y = (size as f32 * 0.20) as i32;
    let body_h = (size as f32 * 0.46) as i32;
    let pin_h = (size as f32 * 0.16) as i32;

    for y in 0..size as i32 {
        for x in 0..size as i32 {
            let color = if y >= margin_y + body_h && y < margin_y + body_h + pin_h {
                // 金手指：竖条
                let cell = ((x - margin_x).max(0) / 4) % 2;
                if x >= margin_x && cell == 0 {
                    Some(palette[2])
                } else {
                    None
                }
            } else if x >= margin_x
                && x < size as i32 - margin_x
                && y >= margin_y
                && y < margin_y + body_h
            {
                // 芯片主体 + 左上高光
                let light = (x - margin_x) + (y - margin_y) < body_h + 2;
                Some(if light { palette[0] } else { palette[1] })
            } else {
                None
            };

            if let Some((r, g, b)) = color {
                let index = ((y as u32 * size + x as u32) * 4) as usize;
                pixels[index] = r;
                pixels[index + 1] = g;
                pixels[index + 2] = b;
                pixels[index + 3] = 255;
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_expected_buffer_size() {
        let pixels = rgba(0, 32);
        assert_eq!(pixels.len(), 32 * 32 * 4);
    }

    #[test]
    fn transparent_corners_are_fully_transparent() {
        let pixels = rgba(0, 32);
        assert_eq!(pixels[3], 0, "左上角应透明");
    }

    #[test]
    fn pack_index_wraps() {
        assert_eq!(rgba(9, 16), rgba(1, 16));
    }
}
