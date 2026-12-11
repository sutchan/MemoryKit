macro_rules! texts {
    ($($key:ident => ($en:expr, $cn:expr, $tw:expr)),* $(,)?) => {
        /// 可翻译文案的键。
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(usize)]
        pub enum Key {
            $(
                #[doc = stringify!($key)]
                $key,
            )*
        }

        impl Key {
            /// 文案条目总数。
            pub const COUNT: usize = [$(Key::$key),*].len();
        }

        pub(crate) const TABLE: [(&str, &str, &str); Key::COUNT] = [
            $(($en, $cn, $tw)),*
        ];
    };
}

texts! {
    AppTitle => ("MemoryKit", "MemoryKit 内存管家", "MemoryKit 記憶體管家"),
    Tagline => ("Free up physical memory safely", "安全地回收物理内存", "安全地回收實體記憶體"),

    BtnOptimize => ("Optimize", "立即优化", "立即最佳化"),
    BtnOptimizeFlush => ("Optimize + Flush", "优化并刷新列表", "最佳化並刷新清單"),
    BtnOptions => ("Options", "选项", "選項"),
    BtnAbout => ("About", "关于", "關於"),
    BtnExit => ("Exit", "退出", "結束"),
    BtnApply => ("Apply options", "应用选项", "套用選項"),
    BtnCancel => ("Cancel", "取消", "取消"),
    BtnClose => ("Close", "关闭", "關閉"),
    BtnOpenConfig => ("Open config folder", "打开配置目录", "開啟設定目錄"),

    SectionMemory => ("Physical memory", "物理内存", "實體記憶體"),
    LabelTotal => ("Total", "总量", "總量"),
    LabelUsed => ("Used", "已用", "已用"),
    LabelFree => ("Free", "可用", "可用"),
    LabelUsage => ("Usage", "使用率", "使用率"),
    LabelRecovered => ("Recovered", "已回收", "已回收"),

    StatusIdle => ("Idle", "空闲", "閒置"),
    StatusWorking => ("Optimizing…", "正在优化…", "正在最佳化…"),
    StatusDone => ("Last run finished", "上次优化已完成", "上次最佳化已完成"),
    StatusFailed => ("Last run failed", "上次优化失败", "上次最佳化失敗"),
    StatusNeverRun => ("Not run yet", "尚未执行过", "尚未執行過"),

    ModeAdmin => ("Administrator mode", "管理员模式", "系統管理員模式"),
    ModeStandard => ("Standard user mode", "标准用户模式", "標準使用者模式"),
    ModeStandardHint => (
        "Run as administrator to include services and system processes",
        "以管理员身份运行可优化服务与系统进程",
        "以系統管理員身分執行可最佳化服務與系統處理程序"
    ),

    OptSectionGeneral => ("General", "常规", "一般"),
    OptStartWithWindows => ("Start with Windows", "开机自动启动", "開機自動啟動"),
    OptHideOnStart => ("Hide window on start", "启动时隐藏窗口", "啟動時隱藏視窗"),
    OptMinimizeToTray => ("Minimize to tray on close", "关闭时最小化到托盘", "關閉時最小化至系統匣"),
    OptAlwaysOnTop => ("Always on top", "窗口置顶", "視窗置頂"),
    OptTrayIconPack => ("Tray icon pack", "托盘图标包", "系統匣圖示組"),
    OptIconPackCustom => ("Custom", "自定义", "自訂"),

    OptSectionAuto => ("Automatic optimization", "自动优化", "自動最佳化"),
    OptAutoEnable => ("Enable threshold-based auto optimize", "启用阈值自动优化", "啟用閾值自動最佳化"),
    OptThreshold => ("Optimize when usage exceeds", "内存占用超过", "記憶體使用率超過"),
    OptInterval => ("Check interval", "检查间隔", "檢查間隔"),
    OptIntervalHint => ("3 – 99999 seconds", "3 – 99999 秒", "3 – 99999 秒"),

    OptSectionTarget => ("Targets and safety", "目标与安全", "目標與安全"),
    OptExclusions => ("Excluded processes", "排除进程", "排除處理程序"),
    OptExclusionsHint => (
        "Separate with | , ; or newline; wildcards * and ? supported",
        "用 | 、 ; 或换行分隔；支持 * 与 ? 通配符",
        "用 | 、 ; 或換行分隔；支援 * 與 ? 萬用字元"
    ),
    OptIncludeServices => ("Include services and background processes", "包含服务与后台进程", "包含服務與背景處理程序"),
    OptFlushLists => (
        "Also flush modified page list and purge standby list",
        "同时刷新已修改页列表并清理待机列表",
        "同時刷新已修改頁清單並清理待機清單"
    ),

    OptLanguage => ("Language", "语言", "語言"),
    OptLanguageAuto => ("Follow system", "跟随系统", "跟隨系統"),

    AboutTitle => ("About MemoryKit", "关于 MemoryKit", "關於 MemoryKit"),
    AboutBody => (
        "An independent open-source reimplementation of a Windows memory optimizer, written in Rust.",
        "使用 Rust 独立重写的 Windows 内存优化工具，与 Sordum 无关联。",
        "使用 Rust 獨立重寫的 Windows 記憶體最佳化工具，與 Sordum 無關聯。"
    ),

    TrayShow => ("Show main window", "显示主窗口", "顯示主視窗"),
    TrayOptimize => ("Optimize now", "立即优化", "立即最佳化"),
    TrayExit => ("Exit", "退出", "結束"),
    TrayTooltip => ("MemoryKit – {usage}% used", "MemoryKit – 已用 {usage}%", "MemoryKit – 已用 {usage}%"),

    DialogErrorTitle => ("Error", "出错了", "發生錯誤"),
    DialogInfoTitle => ("Information", "提示", "提示"),
    ErrElevationRequired => (
        "This action needs administrator privileges.",
        "此操作需要管理员权限。",
        "此操作需要系統管理員權限。"
    ),
    ErrNothingToDo => (
        "No process needed optimization.",
        "没有需要优化的进程。",
        "沒有需要最佳化的處理程序。"
    ),
    NotifyOptimized => (
        "{freed} recovered · {count} processes",
        "已回收 {freed} · {count} 个进程",
        "已回收 {freed} · {count} 個處理程序"
    ),

    ReportScanned => ("Scanned", "已扫描", "已掃描"),
    ReportExcluded => ("Excluded", "已排除", "已排除"),
    ReportSkipped => ("Skipped", "已跳过", "已略過"),
    ReportFailed => ("Failed", "失败", "失敗"),
    ReportDuration => ("Duration", "耗时", "耗時"),
}

