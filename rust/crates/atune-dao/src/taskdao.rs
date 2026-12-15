//! 对应 server/dao/taskdao.go。
use atune_common::error::AtuneResult;
use atune_common::pagination::PaginationQ;
use atune_db::with_db;
use atune_model::Tasks;

use crate::helpers;

fn hydrate(db: &atune_db::Database, mut task: Tasks) -> Tasks {
    if let Some(tune) = db.tunes.iter().find(|tune| tune.id == task.tune_id) {
        task.tune = tune.clone();
    }
    task
}
