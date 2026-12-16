//! 对应 server/service/tags.go。
use std::sync::Arc;

use atune_dao::atunemanagedao;
use atune_plugin::tag::{callback_arc, Tag, TagType};
use atune_plugin::{global_client, set_global_client, PluginClient};

pub fn build_tags(uuids: &[String]) -> Vec<Tag> {
    let mut tags = Vec::new();
    for uuid in uuids {
        let installed = atunemanagedao::is_exist(uuid).unwrap_or(false);
        if installed {
            tags.push(Tag { uuid: uuid.clone(), tag_type: TagType::Ok, data: "atune".to_string() });
        } else {
            tags.push(Tag { uuid: uuid.clone(), tag_type: TagType::Error, data: String::new() });
        }
    }
    tags
}

