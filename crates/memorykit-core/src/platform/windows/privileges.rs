//! 权限探测与特权开启。

use std::mem::{size_of, zeroed};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, GetTokenInformation, LookupPrivilegeValueW, TokenElevation,
    LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_ELEVATION,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// 调试特权：打开 SYSTEM / 服务进程所需。
pub const SE_DEBUG: &str = "SeDebugPrivilege";
/// 单一进程配置特权：`NtSetSystemInformation(SystemMemoryListInformation)` 所需。
pub const SE_PROFILE_SINGLE_PROCESS: &str = "SeProfileSingleProcessPrivilege";
/// 提高配额特权。
pub const SE_INCREASE_QUOTA: &str = "SeIncreaseQuotaPrivilege";

/// 当前进程是否以管理员（高完整性）运行。
pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation: TOKEN_ELEVATION = zeroed();
        let mut returned = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut TOKEN_ELEVATION as *mut core::ffi::c_void,
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        );
        let _ = CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

/// 尝试为当前进程开启某个特权，返回是否成功。
pub fn enable(name: &str) -> bool {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return false;
        }

        let wide = to_wide(name);
        let mut luid: LUID = zeroed();
        if LookupPrivilegeValueW(std::ptr::null(), wide.as_ptr(), &mut luid) == 0 {
            let _ = CloseHandle(token);
            return false;
        }

        let mut privileges: TOKEN_PRIVILEGES = zeroed();
        privileges.PrivilegeCount = 1;
        privileges.Privileges[0] = LUID_AND_ATTRIBUTES {
            Luid: luid,
            Attributes: SE_PRIVILEGE_ENABLED,
        };

        let ok = AdjustTokenPrivileges(token, 0, &privileges, 0, null_mut(), null_mut());
        let _ = CloseHandle(token);
        ok != 0
    }
}

/// 把字符串转成以 0 结尾的 UTF-16。
pub fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_terminates_with_zero() {
        let wide = to_wide("SeDebugPrivilege");
        assert_eq!(*wide.last().unwrap(), 0);
        assert_eq!(wide.len(), "SeDebugPrivilege".len() + 1);
    }
}
