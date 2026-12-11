//! 退出码映射：把库层错误翻译为 CLI 退出码。
//!
//! 契约见 `docs/CLI规范.md` 第 4 节：0 成功 / 1 运行失败 / 2 参数错误 / 3 需要管理员权限。
//! 其中退出码 2 由 clap 解析阶段直接产生，不经过本模块。

use memorykit_core::error::Error;

/// 运行失败（枚举失败、磁盘错误等）。
pub const FAILURE: u8 = 1;

/// 参数错误（未知配置键、越界取值等）。
pub const USAGE: u8 = 2;

/// 需要管理员权限。
pub const NEEDS_ELEVATION: u8 = 3;

/// 把运行期错误映射为退出码。
pub fn code_for(err: &Error) -> u8 {
    if err.needs_elevation() {
        NEEDS_ELEVATION
    } else {
        FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_errors_map_to_one() {
        assert_eq!(code_for(&Error::Config("配置损坏".to_string())), FAILURE);
        assert_eq!(code_for(&Error::Unsupported("当前平台不支持")), FAILURE);
        assert_eq!(
            code_for(&Error::Io(std::io::Error::other("磁盘满"))),
            FAILURE
        );
    }

    #[test]
    fn elevation_errors_map_to_three() {
        assert_eq!(
            code_for(&Error::PrivilegeDenied("需要管理员权限")),
            NEEDS_ELEVATION
        );
        assert_eq!(code_for(&Error::win32("OpenProcess", 5)), NEEDS_ELEVATION);
        assert_eq!(
            code_for(&Error::win32("NtSetSystemInformation", 0xC000_0022)),
            NEEDS_ELEVATION
        );
        assert_eq!(
            code_for(&Error::win32("NtSetSystemInformation", 0xC000_0061)),
            NEEDS_ELEVATION
        );
    }

    #[test]
    fn other_win32_codes_map_to_one() {
        assert_eq!(
            code_for(&Error::win32("CreateToolhelp32Snapshot", 1)),
            FAILURE
        );
    }
}
