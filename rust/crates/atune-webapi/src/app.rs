//! 对应 web/src/App.vue 与 main.ts 中的应用装配。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppComponent {
    pub name: String,
    pub tag: String,
    pub source: String,
}

impl AppComponent {
