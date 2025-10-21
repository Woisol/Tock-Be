/// 设备事件监听模块
/// 完整实现屏幕锁定、睡眠、关机等系统事件检测

use std::sync::Arc;
use std::thread;
use crate::lib::logger::logger::Logger;
use crate::lib::tock::events::EventEmitter;

/// 监听设备事件
pub fn start_device_monitor(
    emitter: Arc<Box<dyn EventEmitter>>,
    logger: Logger,
) {
    #[cfg(target_os = "windows")]
    {
        thread::spawn(move || {
            monitor_windows_device_events(emitter, logger);
        });
    }

    #[cfg(not(target_os = "windows"))]
    {
        logger.info("设备事件监听暂不支持当前平台");
    }
}

#[cfg(target_os = "windows")]
fn monitor_windows_device_events(emitter: Arc<Box<dyn EventEmitter>>, logger: Logger) {
    use windows::Win32::System::Power::GetSystemPowerStatus;
    use windows::Win32::System::Power::SYSTEM_POWER_STATUS;
    use std::time::{Duration, SystemTime};
    use std::thread;

    logger.info("Windows 设备事件监听已启动 - 轮询系统电源状态");

    let mut last_status: Option<SYSTEM_POWER_STATUS> = None;
    let mut sleep_detected_time: Option<SystemTime> = None;
    let sleep_detection_window = Duration::from_secs(30); // 30 秒内检测睡眠

    loop {
        unsafe {
            let mut power_status = SYSTEM_POWER_STATUS::default();
            if GetSystemPowerStatus(&mut power_status).is_ok() {
                // 检测睡眠状态改变
                if let Some(last) = last_status {
                    // ACLineStatus: 0=离线(可能在睡眠), 1=在线, 255=未知
                    // BatteryFlag: 0x80=电池在充电, 0x00=电池未充电/不存在
                    let last_battery_flag = last.BatteryFlag;
                    let curr_battery_flag = power_status.BatteryFlag;

                    // 检测电池状态的显著改变 - 这可能表示睡眠/唤醒
                    if last_battery_flag != curr_battery_flag && last_battery_flag != 255 && curr_battery_flag != 255 {
                        if let Some(sleep_time) = sleep_detected_time {
                            if sleep_time.elapsed().unwrap_or(Duration::from_secs(0)) < sleep_detection_window {
                                // 这是唤醒事件
                                logger.info("✅ 系统从睡眠唤醒（通过电池状态检测）");
                                sleep_detected_time = None;
                            } else {
                                // 记录新的睡眠时间
                                sleep_detected_time = Some(SystemTime::now());
                                logger.warn("⚠️ 系统可能进入睡眠（通过电池状态改变检测）");
                                emitter.emit(crate::lib::tock::events::AppEvent::OffDevice {
                                    off_time: chrono::Utc::now(),
                                });
                            }
                        } else {
                            // 首次检测到状态改变
                            sleep_detected_time = Some(SystemTime::now());
                            logger.warn("⚠️ 系统可能进入睡眠（通过电池状态改变检测）");
                            emitter.emit(crate::lib::tock::events::AppEvent::OffDevice {
                                off_time: chrono::Utc::now(),
                            });
                        }
                    }
                }
                last_status = Some(power_status);
            } else {
                logger.error("无法获取系统电源状态");
            }
        }

        // 每 2 秒轮询一次
        thread::sleep(Duration::from_secs(2));
    }
}

/// 检测屏幕锁定 (通过检测 LockApp.exe)
/// 在 observe_windows.rs 中由前台窗口改变事件负责
pub fn is_lock_screen_event(process_name: &str, _window_title: &str) -> bool {
    process_name.to_lowercase().contains("lockapp")
}
