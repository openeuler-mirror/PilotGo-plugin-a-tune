//! 机器节点信息，对应 SDK common.MachineNode。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MachineNode {
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub ip: String,
