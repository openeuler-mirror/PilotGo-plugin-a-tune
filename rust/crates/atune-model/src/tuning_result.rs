//! 调优迭代与最终结果，对应 model.TuningIterResult / TuningResults。
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TuningIterResult {
    #[serde(rename = "step", default)]
    pub tuning_step: String,
    #[serde(rename = "recommand_parameters", default)]
    pub recommand_parameters: Value,
    #[serde(rename = "evaluation_value", default)]
    pub evaluation_value: Value,
    #[serde(rename = "performance_improvement", default)]
    pub performance_improvement: Value,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TuningResults {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub task_id: i32,
    #[serde(default)]
    pub machine_uuid: String,
    #[serde(default)]
    pub tuning_result: String,
    #[serde(default)]
    pub final_optimization_result: String,
    #[serde(default)]
    pub final_evaluation_value: String,
    #[serde(default)]
    pub baseline_performance: String,
}

impl TuningResults {
    pub fn has_content(&self) -> bool {
        !self.tuning_result.is_empty() || !self.final_optimization_result.is_empty()
    }
}
