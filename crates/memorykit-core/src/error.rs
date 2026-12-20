//! 错误类型。

/// 结果别名。
pub type Result<T> = std::result::Result<T, Error>;

/// MemoryKit 统一错误。
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Windows API 调用失败，携带函数名与 `GetLastError`/NTSTATUS。
    #[error("{op} 调用失败（错误码 {code}）")]
    Win32 {
        /// 失败的 API 名称。
        op: &'static str,
        /// 原始错误码。
        code: u32,
    },

    /// 文件或目录读写失败。
    #[error("文件操作失败：{0}")]
    Io(#[from] std::io::Error),

    /// 配置不合法或无法解析。
    #[error("配置错误：{0}")]
    Config(String),

    /// 当前平台不支持该能力（例如非 Windows 构建）。
    #[error("当前平台不支持：{0}")]
    Unsupported(&'static str),

    /// 权限不足，通常需要以管理员身份运行。
    #[error("权限不足：{0}")]
    PrivilegeDenied(&'static str),

    /// 命中关键进程保护清单，拒绝执行（PRD FR-19 的硬约束）。
    #[error("受保护进程（{0}），已跳过")]
    Protected(String),
}

impl Error {
    /// 构造一条 Windows 错误。
    pub fn win32(op: &'static str, code: u32) -> Self {
        Error::Win32 { op, code }
    }

    /// 是否需要提示用户“以管理员身份运行”。
    pub fn needs_elevation(&self) -> bool {
        match self {
            Error::Win32 { code, .. } => {
                // 5 = ERROR_ACCESS_DENIED
                // 0xC0000022 = STATUS_ACCESS_DENIED
                // 0xC0000061 = STATUS_PRIVILEGE_NOT_HELD
                *code == 5 || *code == 0xC000_0022 || *code == 0xC000_0061
            }
            Error::PrivilegeDenied(_) => true,
            _ => false,
        }
    }

    /// 面向用户的一句话说明。
    pub fn user_message(&self) -> String {
        if self.needs_elevation() {
            return "需要管理员权限才能完成该操作".to_string();
        }
        self.to_string()
    }
}

/// 读取 `GetLastError` 并包装成 [`Error`]。
#[cfg(windows)]
pub(crate) fn last_error(op: &'static str) -> Error {
    Error::win32(op, unsafe {
        windows_sys::Win32::Foundation::GetLastError()
    })
}
