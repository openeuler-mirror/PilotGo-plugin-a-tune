//! 时间工具。原项目统一使用 "2006-01-02 15:04:05" 格式。
use chrono::{Local, NaiveDateTime};

pub const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

pub fn now_string() -> String {
    Local::now().format(TIME_FORMAT).to_string()
}

pub fn format_seconds(secs: i64) -> String {
    match chrono::DateTime::from_timestamp(secs, 0) {
        Some(dt) => dt.format(TIME_FORMAT).to_string(),
        None => String::new(),
    }
}

pub fn parse(value: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").ok()
}

pub fn is_expired(value: &str, now: NaiveDateTime) -> bool {
    match parse(value) {
        Some(ts) => ts < now,
        None => true,
    }
}
