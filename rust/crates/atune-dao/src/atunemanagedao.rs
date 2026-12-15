//! 对应 server/dao/atunemanagedao.go。
use atune_common::error::{AtuneError, AtuneResult};
use atune_db::with_db;
use atune_model::AtuneClient;

pub fn is_exist(uuid: &str) -> AtuneResult<bool> {
    let found = with_db(|db| db.atune_clients.iter().any(|client| client.machine_uuid == uuid));
    Ok(found)
}

pub fn add_atune_client_list(client: &AtuneClient) -> AtuneResult<()> {
    if client.machine_uuid.is_empty() {
        return Err(AtuneError::invalid("machine_uuid 不能为空"));
    }
    with_db(|db| {
        if db.atune_clients.iter().any(|item| item.machine_uuid == client.machine_uuid) {
            return;
        }
