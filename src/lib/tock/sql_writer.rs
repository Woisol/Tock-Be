use std::any::type_name;

use crate::lib::logger::logger::Logger;

struct SQLWriter {
    logger: Logger,
}

impl SQLWriter {
    pub fn new() -> Self {
        Self {
            logger: Logger::create(type_name::<Self>()),
        }
    }

    pub fn write_sql(&self, sql: &str) {
        self.logger.info(&format!("正在写入 SQL 语句: {}", sql));
        // 这里添加实际的 SQL 写入逻辑
    }
}
