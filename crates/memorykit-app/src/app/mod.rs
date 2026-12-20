//! 应用状态：配置草稿、快照、动作入口。

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;
use memorykit_core::config::Config;
use memorykit_core::i18n::Lang;
use memorykit_core::types::MemorySnapshot;
use memorykit_core::{logging, Engine};

use crate::tray::Tray;
use crate::worker::Optimizer;
use crate::{autostart, fonts};

/// 上一次优化的结果状态。
pub(crate) enum Status {
    /// 尚未执行。
    NeverRun,
    /// 正在执行。
    Working,
    /// 成功。
    Done,
    /// 失败，附带原因。
    Failed(String),
}

/// GUI 应用。
pub struct MemoryKitApp {
    pub(crate) engine: Engine,
    pub(crate) optimizer: Optimizer,
    pub(crate) config: Config,
    pub(crate) draft: Config,
    pub(crate) config_path: PathBuf,
    pub(crate) lang: Lang,
    pub(crate) cjk_ready: bool,
    pub(crate) snapshot: MemorySnapshot,
    pub(crate) status: Status,
    pub(crate) last_recovered: Option<(u64, u32)>,
    pub(crate) notice: Option<String>,
    pub(crate) show_options: bool,
    pub(crate) show_about: bool,
    pub(crate) exclusions_text: String,
    pub(crate) tray: Option<Tray>,
    pub(crate) icon_pack: u8,
    pub(crate) quit: bool,
    first_frame: bool,
    tick_at: Instant,
    last_auto_at: Option<Instant>,
}

impl MemoryKitApp {
    /// 构造应用。
    pub fn new(cc: &eframe::CreationContext<'_>, config: Config, config_path: PathBuf) -> Self {
        let cjk_ready = fonts::install_cjk(&cc.egui_ctx);
        let mut lang = Lang::resolve(&config.language);
        if !cjk_ready && lang != Lang::En {
            logging::write(
                logging::Level::Warn,
                "未找到可用的中文字体，界面语言已回退为英语",
            );
            lang = Lang::En;
        }

        let engine = Engine::with_config(memorykit_core::default_platform(), config.clone());
        let snapshot = engine.snapshot().unwrap_or_default();
        let tray = Tray::new(lang, config.tray_icon_pack);
        if tray.is_none() {
            logging::write(logging::Level::Warn, "托盘图标创建失败，仅保留主窗口");
        }
        let icon_pack = config.tray_icon_pack;

        Self {
            engine,
            optimizer: Optimizer::spawn(),
            draft: config.clone(),
            config,
            config_path,
            lang,
            cjk_ready,
            snapshot,
            status: Status::NeverRun,
            last_recovered: None,
            notice: None,
            show_options: false,
            show_about: false,
            exclusions_text: String::new(),
            tray,
            icon_pack,
            quit: false,
            first_frame: true,
            tick_at: Instant::now(),
            last_auto_at: None,
        }
    }

    /// 触发一次优化。
    pub(crate) fn start_optimize(&mut self) {
        if self.optimizer.is_busy() {
            return;
        }
        self.notice = None;
        let options = self.engine.options_from_config();
        if self.optimizer.request(options) {
            self.status = Status::Working;
        }
    }

    /// 打开选项窗口（复制一份草稿）。
    pub(crate) fn open_options(&mut self) {
        self.draft = self.config.clone();
        self.exclusions_text = self.draft.exclusions.to_legacy_string();
        self.show_options = true;
    }

    /// 应用草稿配置：归一化、落盘、同步注册表与托盘。
    pub(crate) fn apply_options(&mut self, ctx: &egui::Context) {
        let parsed_exclusions = memorykit_core::rules::ExclusionRules::parse(&self.exclusions_text);
        self.draft.exclusions = parsed_exclusions;
        let (normalized, warnings) = self.draft.clone().normalized();
        if let Some(warning) = warnings.first() {
            self.notice = Some(warning.message());
        }

        let previous_autostart = self.config.start_with_windows;
        self.config = normalized.clone();
        self.engine.replace_config(normalized);

        if let Err(err) = self.config.save(&self.config_path) {
            self.notice = Some(format!("配置保存失败：{}", err.user_message()));
        }

        if self.config.start_with_windows != previous_autostart {
            if let Err(message) = autostart::set_enabled(self.config.start_with_windows) {
                self.notice = Some(message);
                self.config.start_with_windows = previous_autostart;
            }
        }

        if self.cjk_ready {
            let new_lang = Lang::resolve(&self.config.language);
            if new_lang != self.lang {
                self.lang = new_lang;
                if let Some(tray) = &mut self.tray {
                    tray.rebuild_menu(self.lang);
                }
            }
        }

        if self.icon_pack != self.config.tray_icon_pack {
            self.icon_pack = self.config.tray_icon_pack;
            if let Some(tray) = &self.tray {
                tray.update_icon(self.icon_pack);
            }
        }

        self.apply_window_flags(ctx);
        self.show_options = false;
    }

    fn apply_window_flags(&self, ctx: &egui::Context) {
        logging::write(
            logging::Level::Info,
            &format!(
                "配置已更新：阈值={}% 间隔={}s 排除={} 项",
                self.config.threshold_percent,
                self.config.interval_secs,
                self.config.exclusions.len()
            ),
        );
        // FR-10 要求“开关立即生效”：置顶不能等下次启动，这里立刻下发一次窗口层级。
        self.apply_window_level(ctx);
    }

    fn refresh_snapshot(&mut self) {
        if let Ok(snapshot) = self.engine.snapshot() {
            self.snapshot = snapshot;
        }
    }

    fn maybe_auto_optimize(&mut self) {
        if !self.config.auto_optimize_enabled || self.optimizer.is_busy() {
            return;
        }
        let interval = Duration::from_secs(self.config.interval_secs as u64);
        if let Some(last) = self.last_auto_at {
            if last.elapsed() < interval {
                return;
            }
        }
        if self.snapshot.used_percent_rounded() < self.config.threshold_percent {
            return;
        }
        self.last_auto_at = Some(Instant::now());
        logging::write(logging::Level::Info, "触发阈值自动优化");
        self.start_optimize();
    }
}

mod runtime;
