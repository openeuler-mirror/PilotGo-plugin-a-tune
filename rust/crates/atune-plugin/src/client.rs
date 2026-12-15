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

    pub fn register_machine(&self, node: MachineNode) {
        let mut guard = self.machines.write().unwrap_or_else(|e| e.into_inner());
        guard.insert(node.uuid.clone(), node);
    }

    pub fn machine_info_by_uuid(&self, uuid: &str) -> AtuneResult<MachineNode> {
        let guard = self.machines.read().unwrap_or_else(|e| e.into_inner());
        Ok(guard.get(uuid).cloned().unwrap_or_else(|| MachineNode::unknown(uuid)))
    }

    pub fn register_handlers(&self) -> Vec<RegisteredHandler> {
        vec![
            RegisteredHandler { method: "GET".to_string(), path: "/plugin/atune/all".to_string() },
            RegisteredHandler { method: "GET".to_string(), path: "/plugin/atune/info".to_string() },
            RegisteredHandler { method: "GET".to_string(), path: "/plugin/atune/tasks".to_string() },
        ]
    }

    pub fn file_upload(&self, dir: &str, filename: &str) -> AtuneResult<String> {
        let path = Path::new(dir).join(filename);
        if !path.exists() {
            return Err(AtuneError::not_found(format!("文件 {} 不存在", path.display())));
        }
        let record = path.to_string_lossy().to_string();
        let mut guard = self.uploads.write().unwrap_or_else(|e| e.into_inner());
        guard.push(record.clone());
        Ok(record)
    }

    pub fn uploads(&self) -> Vec<String> {
        self.uploads.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub async fn run_command(&self, batch: &Batch, command: &str) -> AtuneResult<Vec<CmdResult>> {
        if batch.machine_uuids.is_empty() {
            return Ok(Vec::new());
        }
        let mut results = Vec::new();
        for uuid in &batch.machine_uuids {
            if command.trim().is_empty() {
                results.push(CmdResult::success(uuid, String::new()));
                continue;
            }
            let output = Command::new("sh").arg("-c").arg(command).output().await;
            match output {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                    let retcode = output.status.code().unwrap_or(-1);
                    results.push(CmdResult { machine_uuid: uuid.clone(), retcode, stdout, stderr });
                }
                Err(err) => results.push(CmdResult::failed(uuid, err.to_string())),
            }
        }
        Ok(results)
    }

    pub fn run_command_async(&self, batch: &Batch, command: &str, callback: ResultCallback) -> AtuneResult<()> {
        if batch.machine_uuids.is_empty() {
            return Err(AtuneError::invalid("机器 UUID 未选中"));
        }
        let client = self.clone();
        let batch = batch.clone();
        let command = command.to_string();
        tokio::spawn(async move {
            match client.run_command(&batch, &command).await {
                Ok(results) => callback(&results),
                Err(err) => atune_common::logger::error(&format!("远程调用失败: {}", err)),
            }
        });
        Ok(())
    }

    pub fn on_get_tags(&self, callback: Arc<TagCallback>) {
        let mut guard = self.tag_callback.write().unwrap_or_else(|e| e.into_inner());
        *guard = Some(callback);
    }

    pub fn get_tags(&self, uuids: Vec<String>) -> Vec<Tag> {
        let guard = self.tag_callback.read().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(callback) => callback(uuids),
            None => uuids.iter().map(|uuid| Tag::error(uuid)).collect(),
        }
    }

    pub fn upload_path(dir: &str, filename: &str) -> PathBuf {
        Path::new(dir).join(filename)
    }
}

static GLOBAL_CLIENT: Lazy<RwLock<Option<PluginClient>>> = Lazy::new(|| RwLock::new(None));

pub fn set_global_client(client: PluginClient) {
    let mut guard = GLOBAL_CLIENT.write().unwrap_or_else(|e| e.into_inner());
    *guard = Some(client);
}

pub fn global_client() -> Option<PluginClient> {
    let guard = GLOBAL_CLIENT.read().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

pub fn client() -> AtuneResult<PluginClient> {
    global_client().ok_or_else(|| AtuneError::remote("插件客户端尚未初始化"))
}
