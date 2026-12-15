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
    pub version: String,
    pub menu_name: String,
    pub icon: String,
    pub dial_timeout: u64,
    pub extentions: Vec<Extention>,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Clone)]
pub struct ServiceRegistrar {
    options: RegistryOptions,
}

impl ServiceRegistrar {
    pub fn new(options: RegistryOptions) -> AtuneResult<Self> {
        if options.service_name.is_empty() {
            return Err(AtuneError::invalid("service_name 不能为空"));
        }
        if options.endpoints.is_empty() {
            return Err(AtuneError::invalid("etcd endpoints 不能为空"));
        }
        Ok(Self { options })
    }

    pub fn service_addr(&self) -> &str {
        &self.options.service_addr
    }

    pub fn service_name(&self) -> &str {
        &self.options.service_name
    }

    pub fn register(&self) -> AtuneResult<()> {
        atune_common::logger::info(&format!(
            "register plugin {} to {:?}",
            self.options.service_name, self.options.endpoints
        ));
        Ok(())
    }

    pub fn deregister(&self) -> AtuneResult<()> {
        atune_common::logger::info(&format!("deregister plugin {}", self.options.service_name));
        Ok(())
    }

    pub fn options(&self) -> &RegistryOptions {
        &self.options
    }
}
