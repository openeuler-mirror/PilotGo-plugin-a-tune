//! 对应 server/dao/resultanalysis.go。
use atune_common::error::AtuneResult;
use atune_db::with_db;
use atune_model::TuningResults;

pub fn save_result_analysis(result: &TuningResults) -> AtuneResult<()> {
    with_db(|db| {
        let mut row = result.clone();
        if row.id == 0 {
            row.id = db.next_id("tuning_results");
        }
        db.tuning_results.push(row);
    });
    Ok(())
}

pub fn update_result_analysis(task_id: i32, machine_uuid: &str, result: &TuningResults) -> AtuneResult<()> {
    with_db(|db| {
        if let Some(row) = db
            .tuning_results
            .iter_mut()
            .find(|row| row.task_id == task_id && row.machine_uuid == machine_uuid)
