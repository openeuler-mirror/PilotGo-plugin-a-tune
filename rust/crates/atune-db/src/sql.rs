//! SQL 片段构造器。原项目使用 GORM，这里保留等价 DSN 与迁移 SQL。

pub fn dsn(user: &str, password: &str, host: &str, port: u16, database: &str) -> String {
    format!(
        "{}:{}@({}:{})/{}?charset=utf8mb4&parseTime=true",
        user, password, host, port, database
    )
}

pub fn server_dsn(user: &str, password: &str, host: &str, port: u16) -> String {
    format!("{}:{}@({}:{})/?charset=utf8mb4&parseTime=true", user, password, host, port)
}

