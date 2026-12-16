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

pub fn tag_callback() -> Arc<atune_plugin::TagCallback> {
    callback_arc(|uuids| build_tags(&uuids))
}

pub fn get_tags() {
    if let Some(client) = global_client() {
        client.on_get_tags(tag_callback());
    }
}

pub fn get_tags_with(client: &PluginClient, uuids: &[String]) -> Vec<Tag> {
    client.get_tags(uuids.to_vec())
}

pub fn install_tag_callback(client: PluginClient) {
    client.on_get_tags(tag_callback());
    set_global_client(client);
}
