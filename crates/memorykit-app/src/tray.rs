//! 系统托盘：菜单、提示气泡、动态图标。

use eframe::egui;
use memorykit_core::i18n::{tf, Key, Lang};
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::icon;

/// 托盘资源与菜单项句柄。
pub struct Tray {
    handle: TrayIcon,
    pub show_item: MenuItem,
    pub optimize_item: MenuItem,
    pub exit_item: MenuItem,
}

impl Tray {
    /// 创建托盘；失败时返回 `None`，主窗口照常可用。
    pub fn new(lang: Lang, pack: u8) -> Option<Self> {
        let menu = Menu::new();
        let show_item = MenuItem::new(memorykit_core::i18n::t(lang, Key::TrayShow), true, None);
        let optimize_item =
            MenuItem::new(memorykit_core::i18n::t(lang, Key::TrayOptimize), true, None);
        let exit_item = MenuItem::new(memorykit_core::i18n::t(lang, Key::TrayExit), true, None);

        menu.append(&show_item).ok()?;
        menu.append(&optimize_item).ok()?;
        menu.append(&PredefinedMenuItem::separator()).ok()?;
        menu.append(&exit_item).ok()?;

        let icon = Icon::from_rgba(icon::rgba(pack, 32), 32, 32).ok()?;
        let handle = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("MemoryKit")
            .with_icon(icon)
            .build()
            .ok()?;

        Some(Self {
            handle,
            show_item,
            optimize_item,
            exit_item,
        })
    }

    /// 更新提示文本，例如 `MemoryKit – 42% used`。
    pub fn update_tooltip(&self, lang: Lang, usage: u8) {
        let text = tf(lang, Key::TrayTooltip, &[("usage", &usage.to_string())]);
        let _ = self.handle.set_tooltip(Some(text));
    }

    /// 切换图标包时重建图标。
    pub fn update_icon(&self, pack: u8) {
        if let Ok(icon) = Icon::from_rgba(icon::rgba(pack, 32), 32, 32) {
            let _ = self.handle.set_icon(Some(icon));
        }
    }

    /// 语言切换后重建菜单文案（菜单项文本只支持写时创建，这里重建整个托盘）。
    pub fn rebuild_menu(&mut self, lang: Lang) {
        let menu = Menu::new();
        let show_item = MenuItem::new(memorykit_core::i18n::t(lang, Key::TrayShow), true, None);
        let optimize_item =
            MenuItem::new(memorykit_core::i18n::t(lang, Key::TrayOptimize), true, None);
        let exit_item = MenuItem::new(memorykit_core::i18n::t(lang, Key::TrayExit), true, None);
        if menu.append(&show_item).is_err() || menu.append(&optimize_item).is_err() {
            return;
        }
        if menu.append(&PredefinedMenuItem::separator()).is_err()
            || menu.append(&exit_item).is_err()
        {
            return;
        }
        let _ = self.handle.set_menu(Some(Box::new(menu)));
        self.show_item = show_item;
        self.optimize_item = optimize_item;
        self.exit_item = exit_item;
    }

    /// 把窗口图标转成 egui 需要的格式。
    pub fn viewport_icon(pack: u8) -> egui::IconData {
        egui::IconData {
            rgba: icon::rgba(pack, 64),
            width: 64,
            height: 64,
        }
    }
}
