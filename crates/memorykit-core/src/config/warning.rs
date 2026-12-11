/// 归一化过程中产生的提示。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigWarning {
    /// 间隔被钳制到合法区间。
    IntervalClamped(u32, u32),
    /// 阈值被钳制到合法区间。
    ThresholdClamped(u8, u8),
    /// 图标包索引越界。
    IconPackClamped(u8),
    /// schema 版本比当前程序更新。
    NewerSchema(u32),
    /// 语言标签无法识别。
    UnknownLanguage(String),
    /// 配置文件无法读取或解析，已回退到默认值。
    Unreadable(String),
}

impl ConfigWarning {
    /// 面向用户的说明。
    pub fn message(&self) -> String {
        match self {
            ConfigWarning::IntervalClamped(from, to) => {
                format!("自动优化间隔 {from}s 超出范围，已调整为 {to}s")
            }
            ConfigWarning::ThresholdClamped(from, to) => {
                format!("阈值 {from}% 超出范围，已调整为 {to}%")
            }
            ConfigWarning::IconPackClamped(value) => {
                format!("托盘图标包 {value} 不存在，已回退到第 1 套")
            }
            ConfigWarning::NewerSchema(version) => {
                let current = super::SCHEMA_VERSION;
                format!("配置文件 schema v{version} 比程序支持的 v{current} 更新，已按兼容模式读取")
            }
            ConfigWarning::UnknownLanguage(tag) => format!("未知语言 {tag}，已回退到自动检测"),
            ConfigWarning::Unreadable(reason) => {
                format!("配置文件无法读取或解析（{reason}），已回退到默认配置")
            }
        }
    }
}
