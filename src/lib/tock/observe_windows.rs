use std::{any::type_name, sync::Mutex};

use super::super::logger::logger::Logger;

/// Windows 监视者结构体
pub struct ObserveWindows {
    logger: Logger,
}

impl ObserveWindows {
    #[cfg(target_os = "windows")]
    pub fn new() -> Self {
        Self {
            logger: Logger::create(type_name::<Self>()),
        }
    }
    #[cfg(not(target_os = "windows"))]
    pub fn new() -> Self {
        panic!("ObserveWindows 只能在 Windows 平台上使用");
    }

    pub fn observe(&self) {
        // 在这里添加具体的 Windows 监视逻辑
    }
}

// @todo 实现单例模式😢
// static OBSERVE_WINDOWS_INSTANCE: once_cell::sync::Lazy<std::sync::Arc<std::sync::Mutex<ObserveWindows>>> =
//     once_cell::sync::Lazy::new(|| {
//         std::sync::Arc::new(std::sync::Mutex::new(ObserveWindows::new()))
//     });

// pub fn instance() -> Mutex<ObserveWindows> {
//     if let Ok(mut observer) = OBSERVE_WINDOWS_INSTANCE.lock() {
//         observer
//     }
// }