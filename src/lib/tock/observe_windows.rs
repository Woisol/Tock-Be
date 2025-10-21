use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::thread;

use crate::lib::tock::events::EventEmitter;

use super::super::logger::logger::Logger;

#[cfg(target_os = "windows")]
use windows::{
    Win32::Foundation::{CloseHandle, HWND, MAX_PATH},
    Win32::System::ProcessStatus::K32GetModuleFileNameExW,
    Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ},
    Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK},
    Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, GetWindowTextW, GetWindowThreadProcessId, TranslateMessage,
        MSG, EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
    },
};

/// 窗口信息结构体
#[derive(Debug, Clone)]
struct WindowInfo {
    process_name: String,  // 进程名（可执行文件名）
    window_title: String,  // 窗口标题（用于显示）
    start_time: Instant,
}

/// Windows 监视者结构体
pub struct ObserveWindows {
    logger: Logger,
    current_window: Arc<Mutex<Option<WindowInfo>>>,
    emitter: Arc<Box<dyn EventEmitter>>,
}

impl ObserveWindows {
    #[cfg(target_os = "windows")]
    pub fn new(emitter: Box<dyn EventEmitter>) -> Self {
        Self {
            logger: Logger::create("ObserveWindows"),
            current_window: Arc::new(Mutex::new(None)),
            emitter: Arc::new(emitter),
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn new() -> Self {
        panic!("ObserveWindows 只能在 Windows 平台上使用");
    }

    /// Windows 监视逻辑 - 使用事件钩子（事件驱动方式）
    #[cfg(target_os = "windows")]
    pub fn observe(&self) {
        self.logger.info("开始监控 Windows 前台窗口和设备事件");

        let current_window = Arc::clone(&self.current_window);
        let logger = self.logger.clone();
        let emitter = Arc::clone(&self.emitter);

        // 启动设备事件监听线程
        let device_emitter = Arc::clone(&self.emitter);
        let device_logger = logger.clone();
        super::device_monitor::start_device_monitor(device_emitter, device_logger);

        unsafe {
            // 设置 Windows 事件钩子 - 监听前台窗口改变事件
            // EVENT_SYSTEM_FOREGROUND: 当窗口变为前台窗口时触发
            let hook_foreground = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND, // 事件最小值
                EVENT_SYSTEM_FOREGROUND, // 事件最大值
                None,                    // 模块句柄
                Some(Self::win_event_proc_foreground), // 回调函数
                0,                       // 进程ID (0 = 所有进程)
                0,                       // 线程ID (0 = 所有线程)
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS, // 标志，不挂钩自身进程
            );

            if hook_foreground.is_invalid() {
                logger.error("设置前台窗口事件钩子失败！");
                return;
            }

            logger.info("✅ Windows 事件钩子设置成功");

            // 将数据存储到全局静态变量中供回调使用
            {
                let mut global_data = GLOBAL_OBSERVER_DATA.lock().unwrap();
                *global_data = Some(ObserverData {
                    current_window,
                    logger: logger.clone(),
                    emitter,
                });
            }

            logger.info("进入消息循环，等待窗口切换事件...");

            // 进入消息循环，处理 Windows 消息
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn observe(&self) {
        self.logger.error("此功能仅在 Windows 平台可用");
    }

    /// Windows 事件回调函数 - 前台窗口改变
    /// 当前台窗口改变时，Windows 会自动调用此函数
    #[cfg(target_os = "windows")]
    unsafe extern "system" fn win_event_proc_foreground(
        _h_win_event_hook: HWINEVENTHOOK,
        _event: u32,
        hwnd: HWND,
        _id_object: i32,
        _id_child: i32,
        _id_event_thread: u32,
        _dwms_event_time: u32,
    ) {
        // 从全局数据获取观察者信息
        let data = {
            let global_data = GLOBAL_OBSERVER_DATA.lock().unwrap();
            global_data.clone()
        };

        if let Some(observer_data) = data {
            // 使用 unsafe 块获取窗口进程名和标题
            if let Some((process_name, window_title)) = unsafe { Self::get_window_info(hwnd) } {
                let mut window = observer_data.current_window.lock().unwrap();

                match &*window {
                    Some(info) if info.process_name == process_name => {
                        // 进程未改变（可能是同一程序的不同窗口）
                        // 但标题可能变了，静默更新
                        if info.window_title != window_title {
                            let mut updated_info = info.clone();
                            updated_info.window_title = window_title;
                            *window = Some(updated_info);
                        }
                    }
                    Some(_info) => {
                        // 进程已改变，发送应用切换事件
                        observer_data.emitter.emit(
                            crate::lib::tock::events::AppEvent::AppComeToForeground {
                                app_process: process_name.clone(),
                                app_name: window_title.clone(),
                                switch_time: chrono::Utc::now(),
                            }
                        );

                        // 更新为新进程
                        *window = Some(WindowInfo {
                            process_name: process_name.clone(),
                            window_title: window_title.clone(),
                            start_time: Instant::now(),
                        });
                    }
                    None => {
                        // 首次检测到窗口，发送事件
                        observer_data.emitter.emit(
                            crate::lib::tock::events::AppEvent::AppComeToForeground {
                                app_process: process_name.clone(),
                                app_name: window_title.clone(),
                                switch_time: chrono::Utc::now(),
                            }
                        );

                        *window = Some(WindowInfo {
                            process_name: process_name.clone(),
                            window_title: window_title.clone(),
                            start_time: Instant::now(),
                        });
                    }
                }
            }
        }
    }

    /// 获取窗口标题
    #[cfg(target_os = "windows")]
    unsafe fn get_window_title(hwnd: HWND) -> Option<String> {
        if hwnd.is_invalid() {
            return None;
        }

        let mut buffer = [0u16; 512];
        let len = unsafe { GetWindowTextW(hwnd, &mut buffer) };

        if len > 0 {
            let title = String::from_utf16_lossy(&buffer[..len as usize]);
            if !title.is_empty() {
                return Some(title);
            }
        }

        None
    }

    /// 获取窗口的进程名（可执行文件名）
    #[cfg(target_os = "windows")]
    unsafe fn get_process_name(hwnd: HWND) -> Option<String> {
        if hwnd.is_invalid() {
            return None;
        }

        // 获取窗口所属的进程ID
        let mut process_id: u32 = 0;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut process_id));
        }

        if process_id == 0 {
            return None;
        }

        // 打开进程以获取信息
        let process_handle = unsafe {
            OpenProcess(
                PROCESS_QUERY_INFORMATION | PROCESS_VM_READ,
                false,
                process_id,
            )
        };

        if let Ok(handle) = process_handle {
            if handle.is_invalid() {
                return None;
            }

            // 获取进程的可执行文件路径
            let mut path_buffer = [0u16; MAX_PATH as usize];

            let result = unsafe {
                K32GetModuleFileNameExW(
                    handle,
                    None,
                    &mut path_buffer,
                )
            };

            unsafe {
                let _ = CloseHandle(handle);
            }

            if result > 0 {
                let full_path = String::from_utf16_lossy(&path_buffer[..result as usize]);

                // 提取文件名（不包含路径）
                if let Some(file_name) = full_path.split('\\').last() {
                    return Some(file_name.to_string());
                }
            }
        }

        None
    }

    /// 获取窗口的进程名和标题
    #[cfg(target_os = "windows")]
    unsafe fn get_window_info(hwnd: HWND) -> Option<(String, String)> {
        let process_name = unsafe { Self::get_process_name(hwnd) }?;
        let window_title = unsafe { Self::get_window_title(hwnd) }.unwrap_or_else(|| "(无标题)".to_string());//?; 确实存在无标题的 explorer.exe，注意加上
        Some((process_name, window_title))
    }

    /// 获取当前窗口信息（用于外部查询）
    pub fn get_current_window_info(&self) -> Option<(String, String, Duration)> {
        let window = self.current_window.lock().unwrap();
        window.as_ref().map(|info| {
            (
                info.process_name.clone(),
                info.window_title.clone(),
                info.start_time.elapsed(),
            )
        })
    }
}

// 全局观察者数据（用于在回调函数中访问）
#[cfg(target_os = "windows")]
#[derive(Clone)]
struct ObserverData {
    current_window: Arc<Mutex<Option<WindowInfo>>>,
    logger: Logger,
    emitter: Arc<Box<dyn EventEmitter>>,
}

#[cfg(target_os = "windows")]
static GLOBAL_OBSERVER_DATA: Lazy<Arc<Mutex<Option<ObserverData>>>> =
    Lazy::new(|| Arc::new(Mutex::new(None)));

// 单例实现
use once_cell::sync::Lazy;

// static OBSERVE_WINDOWS_INSTANCE: Lazy<Arc<Mutex<ObserveWindows>>> =

/// 获取 ObserveWindows 单例
// pub fn instance() -> Arc<Mutex<ObserveWindows>> {
//     OBSERVE_WINDOWS_INSTANCE.clone()
// }

/// 便捷函数：开始观察（事件驱动方式）
pub fn observe(emitter: Box<dyn EventEmitter>) {
    //! run-time 变量不能提供给静态变量
    let observer = ObserveWindows::new(emitter);
    observer.observe();
}