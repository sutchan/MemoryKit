//! 中文字体注入。
//!
//! egui 内置字体不含 CJK，直接显示中文会变方块。这里从系统字体目录加载单文件 TTF；
//! 找不到时返回 `false`，上层会把界面语言降级为英语（而不是显示豆腐块）。

use eframe::egui;

/// 依次尝试的系统字体（只用单文件 TTF，`.ttc` 字体集合 egui 无法解析）。
const CANDIDATES: [&str; 5] = [
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\Deng.ttf",
    r"c:\Windows\Fonts\simkai.ttf",
    r"C:\Windows\Fonts\msyhl.ttf",
    r"C:\Windows\Fonts\msyh.ttf",
];

/// 安装 CJK 字体，成功返回 `true`。
pub fn install_cjk(ctx: &egui::Context) -> bool {
    for path in CANDIDATES {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("cjk".to_owned(), egui::FontData::from_owned(bytes).into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push("cjk".to_owned());
        }
        ctx.set_fonts(fonts);
        return true;
    }
    false
}
