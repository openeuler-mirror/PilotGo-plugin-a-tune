//! 插件客户端。原实现依赖 PilotGo gRPC；Rust 侧保留相同能力并提供本地命令执行回退。
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use once_cell::sync::Lazy;
use tokio::process::Command;

use atune_common::error::{AtuneError, AtuneResult};

use crate::batch::{Batch, CmdResult, ResultCallback};
use crate::machine::MachineNode;
use crate::tag::{Tag, TagCallback};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredHandler {
    pub method: String,
    pub path: String,
}

#[derive(Clone)]
pub struct PluginClient {
    service_name: String,
    registry_addr: String,
    machines: Arc<RwLock<HashMap<String, MachineNode>>>,
    tag_callback: Arc<RwLock<Option<Arc<TagCallback>>>>,
    uploads: Arc<RwLock<Vec<String>>>,
}

impl PluginClient {
    pub fn new(service_name: impl Into<String>, registry: impl Into<String>) -> AtuneResult<Self> {
        Ok(Self {
            service_name: service_name.into(),
            registry_addr: registry.into(),
            machines: Arc::new(RwLock::new(HashMap::new())),
            tag_callback: Arc::new(RwLock::new(None)),
            uploads: Arc::new(RwLock::new(Vec::new())),
        })
    }

    pub fn service_name(&self) -> &str {
        &self.service_name
    }

    pub fn registry_addr(&self) -> &str {
        &self.registry_addr
    }

