//! 对应 server/dao/tunedao.go。
use std::collections::HashMap;

use atune_common::error::{AtuneError, AtuneResult};
use atune_common::pagination::PaginationQ;
use atune_db::with_db;
use atune_model::{AtuneClient, TaskCommand, Tunes};

use crate::helpers;

pub fn get_tune_command_by_id(tune_id: i32) -> AtuneResult<HashMap<i32, TaskCommand>> {
    let tune = with_db(|db| db.tunes.iter().find(|tune| tune.id == tune_id).cloned());
    match tune {
        Some(tune) => {
            let mut commands = HashMap::new();
            commands.insert(
                tune_id,
                TaskCommand {
                    prepare_command: format!("{} && {}", tune.work_directory, tune.prepare),
                    tune_command: tune.tune,
                    restore_command: tune.restore,
                },
            );
            Ok(commands)
        }
        None => Err(AtuneError::not_found(format!("调优模板 {} 不存在", tune_id))),
    }
}

pub fn query_tunes_no_paged() -> AtuneResult<Vec<Tunes>> {
    let tunes = with_db(|db| db.tunes.clone());
    Ok(tunes)
}

pub fn query_tunes(query: &PaginationQ) -> AtuneResult<(Vec<Tunes>, i64)> {
    let (tunes, total) = with_db(|db| {
        let total = db.tunes.len() as i64;
        (helpers::paginate(&db.tunes, query), total)
    });
    Ok((tunes, total))
}

pub fn save_tune(tune: &Tunes) -> AtuneResult<()> {
    with_db(|db| {
        let mut row = tune.clone();
        if row.id == 0 {
            row.id = db.next_id("tunes");
        }
        db.tunes.push(row);
    });
    Ok(())
}

pub fn update_tune(tune_name: &str, tune: &Tunes) -> AtuneResult<()> {
    let updated = with_db(|db| {
        if let Some(row) = db.tunes.iter_mut().find(|row| row.tune_name == tune_name) {
            if !tune.description.is_empty() {
                row.description = tune.description.clone();
            }
            if !tune.custom_name.is_empty() {
                row.custom_name = tune.custom_name.clone();
            }
            if !tune.update_time.is_empty() {
                row.update_time = tune.update_time.clone();
            }
            if !tune.work_directory.is_empty() {
                row.work_directory = tune.work_directory.clone();
            }
            if !tune.prepare.is_empty() {
                row.prepare = tune.prepare.clone();
            }
            if !tune.tune.is_empty() {
                row.tune = tune.tune.clone();
            }
            if !tune.restore.is_empty() {
                row.restore = tune.restore.clone();
            }
            row.notes = tune.notes.clone();
            true
        } else {
            false
        }
    });
    if updated {
        Ok(())
    } else {
        Err(AtuneError::not_found(format!("调优模板 {} 不存在", tune_name)))
    }
}

pub fn delete_tune(tune_id: i32) -> AtuneResult<()> {
    let deleted = with_db(|db| {
        if db.tasks.iter().any(|task| task.tune_id == tune_id) {
            return false;
        }
        db.tunes.retain(|tune| tune.id != tune_id);
        true
    });
    if deleted {
        Ok(())
    } else {
        Err(AtuneError::database("模板已被任务绑定，不能删除"))
    }
}

pub fn search_tune(search: &str, query: &PaginationQ) -> AtuneResult<(Vec<Tunes>, i64)> {
    let (tunes, total) = with_db(|db| {
        let matched = db
            .tunes
            .iter()
            .filter(|tune| {
                helpers::hits_any(
                    &[tune.tune_name.as_str(), tune.description.as_str(), tune.custom_name.as_str()],
                    search,
                )
            })
            .cloned()
            .collect::<Vec<_>>();
        let total = matched.len() as i64;
        (helpers::paginate(&matched, query), total)
    });
    Ok((tunes, total))
}

pub fn query_tune_machines() -> AtuneResult<Vec<AtuneClient>> {
    let clients = with_db(|db| db.atune_clients.clone());
    Ok(clients)
}

pub fn get_tune_by_name(name: &str) -> Option<Tunes> {
    with_db(|db| db.tunes.iter().find(|tune| tune.tune_name == name).cloned())
}

pub fn all_tunes() -> Vec<Tunes> {
    with_db(|db| db.tunes.clone())
}
