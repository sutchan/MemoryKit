//! MemoryKit 桌面端入口。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod fonts;
mod icon;
mod tray;
mod ui;
mod worker;

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui;
use memorykit_core::config::Config;
use memorykit_core::logging::{self, Level};

fn main() -> eframe::Result<()> {
    if !single_instance() {
        // 已有实例在运行：静默退出，由用户从托盘打开
        return Ok(());
    }

    let config_path = Config::resolve_path();
    logging::init(&log_file(), Level::Info);
    let (config, warnings) = Config::load_or_default(&config_path);
    for warning in &warnings {
        logging::write(Level::Warn, &warning.message());
    }
    logging::write(
        Level::Info,
        &format!(
            "MemoryKit {} 启动（配置：{}）",
            memorykit_core::VERSION,
            config_path.display()
        ),
    );

    let icon_pack = config.tray_icon_pack;
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MemoryKit")
            .with_inner_size([420.0, 400.0])
            .with_min_inner_size([380.0, 320.0])
            .with_icon(Arc::new(tray::Tray::viewport_icon(icon_pack))),
        ..Default::default()
    };

    let result = eframe::run_native(
        "MemoryKit",
        native_options,
        Box::new(move |cc| Ok(Box::new(app::MemoryKitApp::new(cc, config, config_path)))),
    );

    logging::write(Level::Info, "MemoryKit 退出");
    result
}

/// 单实例：用命名互斥体占位，句柄随进程退出由系统回收。
fn single_instance() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows_sys::Win32::System::Threading::CreateMutexW;

        let name: Vec<u16> = "Local\\MemoryKit.SingleInstance"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if handle.is_null() {
            return true;
        }
        // GetLastError 必须在互斥体句柄有效后立即读取，转换成表达式避免尾语句被推断为 ()
        let last_error = unsafe { GetLastError() };
        last_error != ERROR_ALREADY_EXISTS
    }
    #[cfg(not(windows))]
    {
        true
    }
}

fn log_file() -> PathBuf {
    if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(dir)
            .join(memorykit_core::LOG_DIR_RELATIVE_PATH)
            .join("memorykit-gui.log");
    }
    PathBuf::from("memorykit-gui.log")
}
