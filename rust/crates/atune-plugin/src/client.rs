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
