//! 开机自启：写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`。
//!
//! 只动当前用户、只写一个值，不需要管理员权限；关闭开关时删除该值。

/// 自动启动项名称。
pub const VALUE_NAME: &str = "MemoryKit";

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    use windows_sys::Win32::System::Registry::{
        RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ,
    };

    use super::VALUE_NAME;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    fn to_wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// 设置或取消开机自启。
    pub fn set_enabled(enabled: bool) -> Result<(), String> {
        let subkey = to_wide(RUN_KEY);
        let name = to_wide(VALUE_NAME);

        unsafe {
            if enabled {
                let exe = std::env::current_exe()
                    .map_err(|err| format!("无法定位程序路径：{err}"))?;
                let command = format!("\"{}\"", exe.display());
                let data = to_wide(&command);
                let status = RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    subkey.as_ptr(),
                    name.as_ptr(),
                    REG_SZ,
                    data.as_ptr() as *const c_void,
                    (data.len() * std::mem::size_of::<u16>()) as u32,
                );
                if status != 0 {
                    return Err(format!("写注册表失败（错误码 {status}）"));
                }
            } else {
                let status = RegDeleteKeyValueW(HKEY_CURRENT_USER, subkey.as_ptr(), name.as_ptr());
                // 2 = ERROR_FILE_NOT_FOUND：本来就没有，视为成功
                if status != 0 && status != 2 {
                    return Err(format!("删除注册表项失败（错误码 {status}）"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod imp {
    /// 非 Windows 平台不支持。
    pub fn set_enabled(_enabled: bool) -> Result<(), String> {
        Err("仅 Windows 支持开机自启".to_string())
    }
}

pub use imp::set_enabled;
