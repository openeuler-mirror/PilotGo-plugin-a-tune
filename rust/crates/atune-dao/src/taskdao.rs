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

pub fn query_task_lists(query: &PaginationQ) -> AtuneResult<(Vec<Tasks>, i64)> {
    let (tasks, total) = with_db(|db| {
        let mut tasks = db.tasks.clone();
        tasks.sort_by(|a, b| b.id.cmp(&a.id));
        let total = tasks.len() as i64;
        let page = helpers::paginate(&tasks, query);
        (page.into_iter().map(|task| hydrate(db, task)).collect::<Vec<_>>(), total)
    });
    Ok((tasks, total))
}

pub fn save_task(task: &Tasks) -> AtuneResult<i32> {
