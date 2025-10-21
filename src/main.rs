mod lib;
use std::{env, io, thread};

use lib::tock::observe;
use lib::tock::events::{AppEvent, ChannelEventEmitter};

use crate::lib::logger;
use crate::lib::logger::logger::Logger;

fn main() -> io::Result<()> {
    // if env::args().any(|arg| arg == "-m" || arg == "--mono") {
    run_mono();
    // } else {
        // Tauri 模式:由外部程序调用,使用回调方式
        // observe::observe();
    // }
    Ok(())
}

/// 单机模拟模式:创建两个线程,使用 channel 通信
fn run_mono() {
    let logger = Logger::create("Mono");

    // 创建 channel 用于线程间通信
    let (sender, receiver) = crossbeam_channel::unbounded::<AppEvent>();

    // 创建事件发射器
    let emitter = ChannelEventEmitter::new(sender);

    // 线程: 运行 observe 并发送事件
    let logger_clone = logger.clone();
    let observe_thread = thread::spawn(move || {
        // !另一个线程确实需要 clone 一份
        logger_clone.info("观察线程启动...");
        // 将 emitter 传递给 observe 函数
        observe::observe(Box::new(emitter));
    });

    // 接收事件并记录
    // let recorder_thread = thread::spawn(move || {
    while let Ok(event) = receiver.recv() {
        match &event {
            AppEvent::AppComeToForeground { app_process, app_name, switch_time } => {
                logger.info(&format!("[记录] 应用切换到前台: {} ({}) at {}", app_name, app_process, switch_time));
            }
            AppEvent::OffComputer { off_time: sleep_time } => {
                logger.info(&format!("[记录] 电脑休眠 at {}", sleep_time));
            }
        }

        // TODO: 将事件保存到数据库或文件
        // save_event_to_db(&event);
    }
    // });

    // 等待线程完成(实际上会一直运行)
    let _ = observe_thread.join();
}

