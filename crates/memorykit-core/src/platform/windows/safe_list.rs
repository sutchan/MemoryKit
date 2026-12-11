//! 安全护栏：任何时候都不触碰的进程，以及“仅管理员模式才处理”的后台进程。
//!
//! 这一层是产品安全底线（PRD FR-19）：内存优化工具最容易引发蓝屏、登录会话
//! 失效、桌面闪烁，绝大多数事故来自对以下进程动手。

/// 绝对保护：不枚举其工作集，不尝试 OpenProcess。
pub const PROTECTED: &[&str] = &[
    "system",
    "idle",
    "registry",
    "memory compression",
    "secure system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "lsaiso.exe",
    "fontdrvhost.exe",
    "wudfhost.exe",
    // 桌面窗口管理器：修剪工作集会造成瞬时黑屏/重绘
    "dwm.exe",
    // 安全中心与 Defender：修剪会拖慢扫描并可能触发自保护
    "securityhealthservice.exe",
    "msmpeng.exe",
    "nissrv.exe",
];

/// 后台/服务类进程：仅在“包含服务与后台进程”（管理员模式）开启时处理。
pub const SYSTEM: &[&str] = &[
    "svchost.exe",
    "searchindexer.exe",
    "wmiprvse.exe",
    "dllhost.exe",
    "spoolsv.exe",
    "taskhostw.exe",
    "runtimebroker.exe",
    "backgroundtaskhost.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "searchhost.exe",
    "textinputhost.exe",
    "applicationframehost.exe",
];

/// 是否属于绝对保护进程（大小写不敏感）。
pub fn is_protected(process_name: &str) -> bool {
    let name = process_name.trim().to_ascii_lowercase();
    PROTECTED.iter().any(|item| *item == name)
}

/// 是否属于后台/服务类进程（大小写不敏感）。
pub fn is_system(process_name: &str) -> bool {
    let name = process_name.trim().to_ascii_lowercase();
    SYSTEM.iter().any(|item| *item == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_critical_processes_case_insensitively() {
        assert!(is_protected("LSASS.EXE"));
        assert!(is_protected("csrss.exe"));
        assert!(is_protected("Memory Compression"));
        assert!(!is_protected("chrome.exe"));
    }

    #[test]
    fn classifies_background_processes() {
        assert!(is_system("svchost.exe"));
        assert!(!is_system("explorer.exe"));
    }

    #[test]
    fn protected_and_system_do_not_overlap() {
        for name in PROTECTED {
            assert!(
                !SYSTEM.contains(name),
                "{name} 同时出现在保护与后台列表中"
            );
        }
    }
}
