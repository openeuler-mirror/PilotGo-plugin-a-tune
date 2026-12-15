//! etcd 服务注册参数，对应 main.go 中的 registry.NewServiceRegistrar。
use serde::{Deserialize, Serialize};

use atune_common::error::{AtuneError, AtuneResult};

use crate::extention::Extention;
use crate::permission::Permission;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegistryOptions {
    pub endpoints: Vec<String>,
    pub service_addr: String,
    pub service_name: String,
