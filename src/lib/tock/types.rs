use chrono::{DateTime, Utc};

pub type AppId = String;
pub type AppName = String;
pub type ExecutableName = String;
pub type ProcessName = String;
pub type Color = String;
pub type IconName = String;
pub enum ACLevel {
    Public = 0,
    Trusted = 1,
    Self_ = 2,
}
pub struct AppInfo {
    app_id: AppId,
    name: AppName,

    name_windows_exe: ExecutableName,
    name_linux_process: ProcessName,
    name_macos_process: ProcessName,
    name_android_activity: ProcessName,
    name_ios_activity: ProcessName,

    tag: String,
    color: Color,

    app_path_windows: String,
    app_path_linux: String,
    app_path_macos: String,
    app_package_android: String,
    app_path_ios: String,

    icon_name: IconName,
    acl: ACLevel,
}

pub struct AppStatus {
    app_id: AppId,
    last_run_time: DateTime<Utc>,
}

pub struct AppRunTimeRecord {
    app_id: AppId,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
}

pub struct AppRunTimeSummary {
    app_id: AppId,
    date: DateTime<Utc>,
    total_run_time: u64,
}
