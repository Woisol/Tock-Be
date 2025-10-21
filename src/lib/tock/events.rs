use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::lib::tock::types::ProcessName;

use super::types::{AppId, AppName};

/// 应用事件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AppEvent {
    /// 前台应用切换
    AppComeToForeground {
        app_process: ProcessName,
        app_name: AppName,
        switch_time: DateTime<Utc>,
    },

    /// 电脑离线
    OffComputer { off_time: DateTime<Utc> },
    // /// 应用启动
    // AppStarted {
    //     app_id: AppId,
    //     app_name: AppName,
    //     start_time: DateTime<Utc>,
    // },
    // /// 应用停止
    // AppStopped {
    //     app_id: AppId,
    //     app_name: AppName,
    //     end_time: DateTime<Utc>,
    // },
    // /// 应用切换
    // AppSwitched {
    //     from_app_id: Option<AppId>,
    //     to_app_id: AppId,
    //     to_app_name: AppName,
    //     switch_time: DateTime<Utc>,
    // },
}

impl AppEvent {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }
}

/// 事件发射器 trait
/// 根据运行模式,可以有不同的实现
pub trait EventEmitter: Send + Sync {
    fn emit(&self, event: AppEvent);
}

/// Channel 事件发射器 (用于 -m 模式)
pub struct ChannelEventEmitter {
    sender: crossbeam_channel::Sender<AppEvent>,
}

impl ChannelEventEmitter {
    pub fn new(sender: crossbeam_channel::Sender<AppEvent>) -> Self {
        Self { sender }
    }
}

impl EventEmitter for ChannelEventEmitter {
    fn emit(&self, event: AppEvent) {
        let _ = self.sender.send(event);
    }
}

// /// 回调事件发射器 (用于 Tauri 模式)
// pub struct CallbackEventEmitter<F>
// where
//     F: Fn(AppEvent) + Send + Sync,
// {
//     callback: F,
// }

// impl<F> CallbackEventEmitter<F>
// where
//     F: Fn(AppEvent) + Send + Sync,
// {
//     pub fn new(callback: F) -> Self {
//         Self { callback }
//     }
// }

// impl<F> EventEmitter for CallbackEventEmitter<F>
// where
//     F: Fn(AppEvent) + Send + Sync,
// {
//     fn emit(&self, event: AppEvent) {
//         (self.callback)(event);
//     }
// }
