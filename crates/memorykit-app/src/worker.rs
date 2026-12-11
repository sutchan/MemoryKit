//! 后台优化线程：界面永不阻塞在系统调用上。
//!
//! 线程模型：一个常驻工作线程 + 两个 channel（请求/结果）。
//! 同一时刻只允许一个优化在跑，`busy` 标志用于禁用按钮并防止重入。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use memorykit_core::types::{OptimizeOptions, OptimizeReport};
use memorykit_core::{default_platform, Engine};

/// 优化结果，错误已被转换成可直接展示的文本。
pub type OptimizeOutcome = Result<OptimizeReport, String>;

/// 后台优化器句柄。
pub struct Optimizer {
    requests: Sender<OptimizeOptions>,
    results: Receiver<OptimizeOutcome>,
    busy: Arc<AtomicBool>,
}

impl Optimizer {
    /// 启动工作线程。
    pub fn spawn() -> Self {
        let (request_tx, request_rx) = mpsc::channel::<OptimizeOptions>();
        let (result_tx, result_rx) = mpsc::channel::<OptimizeOutcome>();
        let busy = Arc::new(AtomicBool::new(false));
        let thread_busy = Arc::clone(&busy);

        thread::spawn(move || {
            let mut engine = Engine::new(default_platform());
            for options in request_rx {
                let outcome = engine
                    .optimize_with(options)
                    .map_err(|err| err.user_message());
                let _ = result_tx.send(outcome);
                thread_busy.store(false, Ordering::SeqCst);
            }
        });

        Self {
            requests: request_tx,
            results: result_rx,
            busy,
        }
    }

    /// 提交一次优化；已经在跑时返回 `false`。
    pub fn request(&self, options: OptimizeOptions) -> bool {
        if self.busy.load(Ordering::SeqCst) {
            return false;
        }
        self.busy.store(true, Ordering::SeqCst);
        if self.requests.send(options).is_err() {
            self.busy.store(false, Ordering::SeqCst);
            return false;
        }
        true
    }

    /// 非阻塞取结果。
    pub fn poll(&self) -> Option<OptimizeOutcome> {
        self.results.try_recv().ok()
    }

    /// 是否有任务在执行。
    pub fn is_busy(&self) -> bool {
        self.busy.load(Ordering::SeqCst)
    }
}
