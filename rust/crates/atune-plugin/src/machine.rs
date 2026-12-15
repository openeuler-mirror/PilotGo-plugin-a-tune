//! 机器节点信息，对应 SDK common.MachineNode。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct MachineNode {
    #[serde(default)]
    pub uuid: String,
    #[serde(default)]
    pub ip: String,
    #[serde(rename = "cpuArch", default)]
    pub cpu_arch: String,
    #[serde(default)]
    pub os: String,
    #[serde(default)]
    pub hostname: String,
}

impl MachineNode {
    pub fn new(uuid: &str, ip: &str) -> Self {
        Self {
            uuid: uuid.to_string(),
            ip: ip.to_string(),
            cpu_arch: std::env::consts::ARCH.to_string(),
            os: "openEuler".to_string(),
            hostname: uuid.to_string(),
        }
    }

    pub fn unknown(uuid: &str) -> Self {
        Self::new(uuid, "127.0.0.1")
    }

    pub fn is_valid(&self) -> bool {
        !self.uuid.is_empty()
    }
}
