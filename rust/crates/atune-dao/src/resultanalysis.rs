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
