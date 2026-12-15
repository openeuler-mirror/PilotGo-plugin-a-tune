//! 对应 web/src/components 下的 table / myButton / atuneTemplete。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TableProps {
    pub get_data: String,
    pub get_all_data: String,
    pub search_func: String,
    pub del_func: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TablePage {
    pub total: i64,
    pub current_page: usize,
    pub page_size: usize,
    pub small: bool,
    pub background: bool,
}

impl Default for TablePage {
    fn default() -> Self {
        Self { total: 0, current_page: 1, page_size: 10, small: true, background: true }
    }
}

impl TablePage {
    pub fn offset(&self) -> usize {
        self.current_page.saturating_sub(1) * self.page_size
    }

    pub fn page_sizes(&self) -> Vec<usize> {
        vec![10, 20, 25, 50, 75, 100]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ButtonProps {
    pub size: String,
    pub round: bool,
    pub disabled: bool,
    pub button_type: String,
}

impl ButtonProps {
    pub fn small() -> Self {
        Self { size: "small".to_string(), ..Self::default() }
    }

    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemplateProps {
    pub is_tune: bool,
    pub is_update: bool,
    pub selected_edit_row: Option<atune_webapi_tune_row>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct atune_webapi_tune_row {
    pub id: i32,
    pub tune_name: String,
    pub custom_name: String,
}

impl TemplateProps {
    pub fn edit(is_update: bool) -> Self {
        Self { is_tune: true, is_update, selected_edit_row: None }
    }

    pub fn detail() -> Self {
        Self { is_tune: false, is_update: false, selected_edit_row: None }
    }
}

pub fn validate_table_props(props: &TableProps) -> Result<(), String> {
    if props.get_data.is_empty() {
        return Err("getData 必填".to_string());
    }
    if props.search_func.is_empty() {
        return Err("searchFunc 必填".to_string());
    }
    Ok(())
}
