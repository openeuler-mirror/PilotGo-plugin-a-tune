//! 调优迭代与最终结果，对应 model.TuningIterResult / TuningResults。
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TuningIterResult {
    #[serde(rename = "step", default)]
    pub tuning_step: String,
    #[serde(rename = "recommand_parameters", default)]
    pub recommand_parameters: Value,
