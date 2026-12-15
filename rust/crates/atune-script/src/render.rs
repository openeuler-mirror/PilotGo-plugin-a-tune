//! 脚本占位符渲染。
//!
//! 原模板中的脚本常带有 `{tables}`、`{table_size}` 或
//! `will be replaced after running prepare.sh` 这样的占位内容，
//! 这里提供统一的替换逻辑。
use std::collections::BTreeMap;

/// 渲染变量表。
pub type RenderVars = BTreeMap<String, String>;

/// 渲染 `{key}` 形式的占位符，未命中的占位符保持原样。
pub fn render(template: &str, vars: &RenderVars) -> String {
    let mut out = template.to_string();
