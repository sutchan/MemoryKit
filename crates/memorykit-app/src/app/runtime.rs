//! 运行时：结果回收、托盘事件、窗口行为与主循环。
//!
//! 与 `mod.rs` 的状态定义分开，保证单个文件在 200 行以内。

use std::time::{Duration, Instant};

use eframe::egui;
use memorykit_core::logging;
use memorykit_core::types::OptimizeReport;

use super::{MemoryKitApp, Status};
use crate::worker::OptimizeOutcome;

impl MemoryKitApp {
    fn handle_outcome(&mut self, outcome: OptimizeOutcome) {
        match outcome {
            Ok(report) => {
                self.status = Status::Done;
                self.last_recovered = Some((report.recovered_bytes(), report.processes.optimized));
                self.snapshot = report.after;
                self.log_report(&report);
            }
            Err(message) => {
                logging::write(logging::Level::Error, &message);
                self.status = Status::Failed(message);
            }
        }
    }

    fn log_report(&self, report: &OptimizeReport) {
        logging::write(
            logging::Level::Info,
            &format!(
                "优化完成：回收 {} 字节 / 优化 {} 个进程 / 排除 {} / 失败 {} / 耗时 {}ms",
                report.recovered_bytes(),
                report.processes.optimized,
                report.processes.excluded,
                report.processes.failed,
                report.duration.as_millis()
            ),
        );
    }

    fn handle_tray_events(&mut self, ctx: &egui::Context) {
        let Some(tray) = &self.tray else {
            return;
        };
        let mut show = false;
        let mut optimize = false;
        let mut exit = false;
        let receiver = tray_icon::menu::MenuEvent::receiver();
        while let Ok(event) = receiver.try_recv() {
            let id = event.id();
            if id == tray.show_item.id() {
                show = true;
            } else if id == tray.optimize_item.id() {
                optimize = true;
            } else if id == tray.exit_item.id() {
                exit = true;
            }
        }

        if show {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if optimize {
            self.start_optimize();
        }
        if exit {
            self.quit = true;
        }
    }

    fn update_tray(&self) {
        if let Some(tray) = &self.tray {
            tray.update_tooltip(self.lang, self.snapshot.used_percent_rounded());
        }
    }

    pub(crate) fn apply_window_level(&self, ctx: &egui::Context) {
        let level = if self.config.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
    }
}

impl eframe::App for MemoryKitApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.first_frame {
            self.first_frame = false;
            self.apply_window_level(ctx);
            // 托盘创建失败时不能隐藏：否则窗口既不可见、也没有托盘入口可以唤回。
            if self.config.hide_on_start && self.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
        }

        if self.tick_at.elapsed() >= Duration::from_secs(1) {
            self.tick_at = Instant::now();
            self.refresh_snapshot();
            self.maybe_auto_optimize();
            self.update_tray();
        }

        while let Some(outcome) = self.optimizer.poll() {
            self.handle_outcome(outcome);
        }

        self.handle_tray_events(ctx);

        if self.quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if ctx.input(|input| input.viewport().close_requested())
            && self.config.minimize_to_tray
            // 没有托盘时点 X 必须真的关闭，否则窗口会“消失但进程还在”。
            && self.tray.is_some()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        egui::CentralPanel::default().show(ctx, |ui| self.draw_main(ui));
        self.draw_options(ctx);
        self.draw_about(ctx);

        ctx.request_repaint_after(Duration::from_millis(500));
    }
}
