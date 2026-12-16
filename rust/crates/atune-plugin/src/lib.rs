//! PilotGo 插件客户端适配层，对应 server/plugin/plugin_manager.go。
pub mod batch;
pub mod client;
pub mod extention;
pub mod machine;
pub mod permission;
pub mod registry;
pub mod tag;

pub use batch::{Batch, CmdResult, ResultCallback};
pub use client::{global_client, set_global_client, PluginClient};
pub use extention::{Extention, ExtentionType};
pub use machine::MachineNode;
pub use permission::Permission;
pub use tag::{Tag, TagCallback, TagType};
