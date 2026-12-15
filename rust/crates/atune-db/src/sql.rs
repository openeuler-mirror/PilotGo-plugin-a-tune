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

pub fn create_database_sql(database: &str) -> String {
    format!(
        "CREATE DATABASE IF NOT EXISTS {} DEFAULT CHARSET utf8 COLLATE utf8_general_ci",
        escape_ident(database)
    )
}

pub fn create_table_sql(table: &str, columns: &[&str]) -> String {
    let body = columns
        .iter()
        .map(|column| format!("  {} TEXT", escape_ident(column)))
        .collect::<Vec<_>>()
        .join(",\n");
    format!("CREATE TABLE IF NOT EXISTS {} (\n{}\n)", escape_ident(table), body)
}

pub fn escape_ident(ident: &str) -> String {
    format!("`{}`", ident.replace('`', "``"))
}

pub fn escape_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

#[derive(Debug, Default, Clone)]
pub struct SqlBuilder {
    clauses: Vec<String>,
}

impl SqlBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn where_eq(mut self, column: &str, value: &str) -> Self {
        self.clauses.push(format!("{} = {}", column, escape_literal(value)));
        self
    }

    pub fn where_like(mut self, column: &str, value: &str) -> Self {
        self.clauses
            .push(format!("{} LIKE {}", column, escape_literal(&format!("%{}%", value))));
        self
    }

    pub fn where_in(mut self, column: &str, values: &[String]) -> Self {
        let list = values
            .iter()
            .map(|value| escape_literal(value))
            .collect::<Vec<_>>()
            .join(", ");
        self.clauses.push(format!("{} IN ({})", column, list));
        self
    }

    pub fn build_where(&self) -> String {
        if self.clauses.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", self.clauses.join(" AND "))
        }
    }
}
