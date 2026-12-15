//! 对应 server/dao/atunemanagedao.go。
use atune_common::error::{AtuneError, AtuneResult};
use atune_db::with_db;
use atune_model::AtuneClient;

pub fn is_exist(uuid: &str) -> AtuneResult<bool> {
    let found = with_db(|db| db.atune_clients.iter().any(|client| client.machine_uuid == uuid));
    Ok(found)
}
