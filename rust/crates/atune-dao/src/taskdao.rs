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
    let id = with_db(|db| {
        let mut row = task.clone();
        row.id = db.next_id("tasks");
        let id = row.id;
        db.tasks.push(row);
        id
    });
    Ok(id)
}

pub fn update_task(task_id: i32, task: &Tasks) -> AtuneResult<()> {
    with_db(|db| {
        if let Some(row) = db.tasks.iter_mut().find(|row| row.id == task_id) {
            if !task.task_status.is_empty() {
                row.task_status = task.task_status.clone();
            }
            if !task.update_time.is_empty() {
                row.update_time = task.update_time.clone();
            }
            if task.success_count != 0 {
                row.success_count = task.success_count;
            }
            if !task.description.is_empty() {
                row.description = task.description.clone();
            }
        }
    });
    Ok(())
}

pub fn delete_task(task_id: i32) -> AtuneResult<()> {
    with_db(|db| {
        db.run_results.retain(|row| row.task_id != task_id);
        db.tasks.retain(|row| row.id != task_id);
    });
    Ok(())
}

pub fn search_task(search: &str, query: &PaginationQ) -> AtuneResult<(Vec<Tasks>, i64)> {
    let (tasks, total) = with_db(|db| {
        let matched = db
            .tasks
            .iter()
            .filter(|task| {
                helpers::hits_any(
                    &[task.task_name.as_str(), task.description.as_str(), task.task_status.as_str()],
                    search,
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        let total = matched.len() as i64;
        let page = helpers::paginate(&matched, query);
        (page.into_iter().map(|task| hydrate(db, task)).collect::<Vec<_>>(), total)
    });
    Ok((tasks, total))
}

pub fn get_task(task_id: i32) -> Option<Tasks> {
    with_db(|db| db.tasks.iter().find(|task| task.id == task_id).cloned())
}

pub fn all_tasks() -> Vec<Tasks> {
    with_db(|db| db.tasks.clone())
}
