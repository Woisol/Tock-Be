use crate::lib::tock::events::EventEmitter;

use super::super::logger::logger::Logger;
#[cfg(target_os = "windows")]
use super::observe_windows;
use once_cell::sync::Lazy;
use std::{any::type_name, sync::Arc, sync::Mutex};

/// 监视者单例
pub struct Observe {
    logger: Logger,
    emitter: Box<dyn EventEmitter>,
}

impl Observe {
    /// 创建新的监视者实例
    fn new(emitter: Box<dyn EventEmitter>) -> Self {
        Self {
            logger: Logger::create(type_name::<Self>()),
            emitter,
        }
    }

    /// 获取全局监视者单例
    // pub fn instance() -> Arc<Mutex<Observe>> {
    //     OBSERVE_INSTANCE.clone()
    // }

    /// 执行监视
    pub fn observe(self) {

        #[cfg(target_os = "windows")]
        {
            observe_windows::observe(self.emitter);
        }

        #[cfg(target_os = "linux")]
        {
            self.logger.info("正在 Linux 上运行");
            self.observe_linux();
        }

        #[cfg(target_os = "macos")]
        {
            self.logger.info("正在 macOS 上运行");
            self.observe_macos();
        }

        #[cfg(target_os = "android")]
        {
            self.logger.info("正在 Android 上运行");
            self.observe_android();
        }

        #[cfg(target_os = "ios")]
        {
            self.logger.info("正在 iOS 上运行");
            self.observe_ios();
        }

    }

    /// Linux 监视
    fn observe_linux(&self) {
        self.logger.info("Tock is running on Linux");
    }

    /// macOS 监视
    fn observe_macos(&self) {
        self.logger.info("Tock is running on macOS");
    }

    /// Android 监视
    fn observe_android(&self) {
        self.logger.info("Tock is running on Android");
    }

    /// iOS 监视
    fn observe_ios(&self) {
        self.logger.info("Tock is running on iOS");
    }

    /// 获取 logger
    pub fn logger(&self) -> &Logger {
        &self.logger
    }
}

// 使用 once_cell 创建全局单例
// static OBSERVE_INSTANCE: Lazy<Arc<Mutex<Observe>>> =
//     Lazy::new(|| Arc::new(Mutex::new(Observe::new())));

/// 便捷函数：获取全局监视者
// pub fn get_observe() -> Arc<Mutex<Observe>> {
//     Observe::instance()
// }

/// 便捷函数：执行监视
pub fn observe(emitter: Box<dyn EventEmitter>) {
    let observer = Observe::new(emitter);
    // if let Ok(mut observer) = OBSERVE_INSTANCE.lock() {
    // !之前因为 observe(&mut self) 所以需要 observer 是 mut
    observer.observe();
    // }
}
