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
        {
            row.tuning_result = result.tuning_result.clone();
            row.final_optimization_result = result.final_optimization_result.clone();
            row.final_evaluation_value = result.final_evaluation_value.clone();
            row.baseline_performance = result.baseline_performance.clone();
        }
    });
    Ok(())
}

pub fn is_exist_result_analysis(task_id: i32, machine_uuid: &str) -> AtuneResult<bool> {
    let found = with_db(|db| {
        db.tuning_results
            .iter()
            .any(|row| row.task_id == task_id && row.machine_uuid == machine_uuid && row.id != 0)
    });
    Ok(found)
}

pub fn get_result_analysis(task_id: &str, machine_uuid: &str) -> AtuneResult<TuningResults> {
    let task_id = task_id.parse::<i32>().unwrap_or_default();
    let row = with_db(|db| {
        db.tuning_results
            .iter()
            .find(|row| row.task_id == task_id && row.machine_uuid == machine_uuid)
            .cloned()
            .unwrap_or_default()
    });
    Ok(row)
}
