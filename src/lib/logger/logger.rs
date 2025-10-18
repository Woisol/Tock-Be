use chrono::Local;
use colored::*;
use std::{
    fmt,
    sync::{Arc, Mutex},
};

/// 日志级别枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    // Trace = 0,
    Debug = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
    // Fatal = 4,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

impl LogLevel {
    /// 获取带颜色的日志级别字符串
    fn colorize(&self, text: &str) -> ColoredString {
        match self {
            LogLevel::Debug => text.cyan(),
            LogLevel::Info => text.green(),
            LogLevel::Warn => text.yellow(),
            LogLevel::Error => text.red(),
        }
    }
}

/// Logger 配置结构
#[derive(Clone)]
pub struct LoggerConfig {
    /// 最小日志级别
    pub min_level: LogLevel,
    /// 是否显示时间戳
    pub show_timestamp: bool,
    /// 是否显示日志级别
    pub show_level: bool,
    /// 是否使用颜色
    pub use_colors: bool,
    /// 上下文标识（用于区分不同模块）
    pub context: Option<String>,
}

impl Default for LoggerConfig {
    fn default() -> Self {
        Self {
            min_level: LogLevel::Info,
            show_timestamp: true,
            show_level: true,
            use_colors: true,
            context: None,
        }
    }
}

impl LoggerConfig {
    /// 创建新的配置构建器
    pub fn builder() -> LoggerConfigBuilder {
        LoggerConfigBuilder::default()
    }
}

/// Logger 配置构建器
#[derive(Default)]
pub struct LoggerConfigBuilder {
    config: LoggerConfig,
}

impl LoggerConfigBuilder {
    /// 设置最小日志级别
    pub fn min_level(mut self, level: LogLevel) -> Self {
        self.config.min_level = level;
        self
    }

    /// 设置是否显示时间戳
    pub fn show_timestamp(mut self, show: bool) -> Self {
        self.config.show_timestamp = show;
        self
    }

    /// 设置是否显示日志级别
    pub fn show_level(mut self, show: bool) -> Self {
        self.config.show_level = show;
        self
    }

    /// 设置是否使用颜色
    pub fn use_colors(mut self, use_colors: bool) -> Self {
        self.config.use_colors = use_colors;
        self
    }

    /// 设置上下文标识
    pub fn context(mut self, context: impl Into<String>) -> Self {
        self.config.context = Some(context.into());
        self
    }

    /// 构建配置
    pub fn build(self) -> LoggerConfig {
        self.config
    }
}

/// Logger 结构体
pub struct Logger {
    config: Arc<Mutex<LoggerConfig>>,
}

impl Logger {
    /// 创建新的 Logger 实例
    pub fn new(config: LoggerConfig) -> Self {
        Self {
            config: Arc::new(Mutex::new(config)),
        }
    }

    /// 使用默认配置创建 Logger
    pub fn default() -> Self {
        Self::new(LoggerConfig::default())
    }

    /// 使用上下文创建 Logger
    pub fn create(context: impl Into<String>) -> Self {
        Self::new(LoggerConfig {
            context: Some(context.into()),
            ..Default::default()
        })
    }

    /// 更新配置
    pub fn update_config<F>(&self, updater: F)
    where
        F: FnOnce(&mut LoggerConfig),
    {
        if let Ok(mut config) = self.config.lock() {
            updater(&mut config);
        }
    }

    /// 记录日志的内部实现
    fn _log(&self, level: LogLevel, message: &str) {
        let config = match self.config.lock() {
            Ok(cfg) => cfg.clone(),
            Err(_) => return,
        };

        // 检查日志级别
        if level < config.min_level {
            return;
        }

        let mut parts = Vec::new();

        // 添加时间戳
        if config.show_timestamp {
            let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string();
            if config.use_colors {
                parts.push(timestamp.bright_black().to_string());
            } else {
                parts.push(timestamp);
            }
        }

        // 添加日志级别
        if config.show_level {
            let level_str = format!("{}", level);
            if config.use_colors {
                parts.push(level.colorize(&level_str).to_string());
            } else {
                parts.push(level_str);
            }
        }

        // 添加上下文
        if let Some(ctx) = &config.context {
            let context_str = format!("[{}]", ctx);
            if config.use_colors {
                parts.push(context_str.bright_blue().to_string());
            } else {
                parts.push(context_str);
            }
        }

        // 添加消息
        if config.use_colors {
            match level {
                LogLevel::Error => {
                    parts.push(message.red().to_string());
                }
                LogLevel::Warn => {
                    parts.push(message.yellow().to_string());
                }
                _ => {
                    parts.push(message.to_string());
                }
            }
        } else {
            parts.push(message.to_string());
        }

        // 输出日志
        println!("{}", parts.join(" "));
    }

    /// Debug 级别日志
    pub fn debug(&self, message: &str) {
        self._log(LogLevel::Debug, message);
    }

    /// Info 级别日志
    pub fn info(&self, message: &str) {
        self._log(LogLevel::Info, message);
    }

    /// Warn 级别日志
    pub fn warn(&self, message: &str) {
        self._log(LogLevel::Warn, message);
    }

    /// Error 级别日志
    pub fn error(&self, message: &str) {
        self._log(LogLevel::Error, message);
    }
}

// !要留着因为 log 时 clone 了一份 config 😂
// !不是你 rust 注释也要管啊😅
impl Clone for Logger {
    fn clone(&self) -> Self {
        Self {
            config: Arc::clone(&self.config),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logger_basic() {
        let logger = Logger::default();
        logger.info("这是一条信息日志");
        logger.warn("这是一条警告日志");
        logger.error("这是一条错误日志");
    }

    #[test]
    fn test_logger_with_context() {
        let logger = Logger::create("TestModule");
        logger.info("带上下文的日志");
    }

    #[test]
    fn test_logger_config() {
        let config = LoggerConfig::builder()
            .min_level(LogLevel::Info)
            .context("CustomContext")
            .show_timestamp(true)
            .use_colors(true)
            .build();

        let logger = Logger::new(config);
        logger.debug("调试信息，不应该显示");
        logger.info("普通信息");
    }
}
