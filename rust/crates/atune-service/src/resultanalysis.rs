//! 对应 server/service/resultanalysis.go，解析 atune-adm 调优日志。
use std::collections::HashMap;

use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use atune_common::error::AtuneResult;
use atune_dao::{resultanalysis as analysis_dao, runresultdao};
use atune_model::{TuningIterResult, TuningResults};

use crate::commands::COMMAND_TYPE_TUNE;

static RE_STEP: Lazy<Regex> = Lazy::new(|| Regex::new(r"\((\d+)/\d+\)").unwrap());
static RE_PARAMS: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"The \d+th recommand parameters is: (.+)").unwrap());
static RE_EVALUATION: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"evaluation value: ([^\n]+)").unwrap());
static RE_PAIR: Lazy<Regex> = Lazy::new(|| Regex::new(r"\(([^)]+)\)\(([^)]+)\)").unwrap());
static RE_FINAL_OPT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"The final optimization result is: ([^\n]+)").unwrap());
static RE_FINAL_EVAL: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"The final evaluation value is: (.+)").unwrap());
static RE_BASELINE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"Baseline Performance is: \(([^)]+)\)").unwrap());
static RE_KEY_VALUE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(\w+)=([\w.]+)").unwrap());

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedTuning {
    pub iterations: Vec<TuningIterResult>,
    pub final_optimization: Value,
    pub final_evaluation: Value,
    pub baseline: Value,
}

pub fn parse_tuning_log(log: &str) -> ParsedTuning {
    let mut parsed = ParsedTuning::default();
    let mut current = TuningIterResult::default();
    for line in log.lines() {
        if line.contains("Current Tuning Progress") {
            if let Some(caps) = RE_STEP.captures(line) {
                current.tuning_step = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            }
        } else if line.contains("recommand parameters") {
            if let Some(caps) = RE_PARAMS.captures(line) {
                let input = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
                current.recommand_parameters = to_value(extract_key_value(input));
            }
        } else if line.contains("th evaluation value") {
            if let Some(caps) = RE_EVALUATION.captures(line) {
                let value = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
                if let Some(pair) = RE_PAIR.captures(value) {
                    let eval = pair.get(1).map(|m| m.as_str()).unwrap_or_default();
                    let percent = pair.get(2).map(|m| m.as_str()).unwrap_or_default();
                    current.evaluation_value = to_value(extract_key_value(eval));
                    current.performance_improvement = serde_json::json!(
                        percent.trim_end_matches('%').parse::<f64>().unwrap_or(0.0)
                    );
                    parsed.iterations.push(current.clone());
                }
            }
        } else if line.contains("The final optimization result") {
            if let Some(caps) = RE_FINAL_OPT.captures(line) {
                let input = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
                parsed.final_optimization = to_value(extract_key_value(input));
            }
        } else if line.contains("The final evaluation value") {
            if let Some(caps) = RE_FINAL_EVAL.captures(line) {
                let input = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
                parsed.final_evaluation = to_value(extract_key_value(input));
            }
        } else if line.contains("Baseline Performance is:") {
            if let Some(caps) = RE_BASELINE.captures(line) {
                let input = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
                parsed.baseline = to_value(extract_key_value(input));
            }
        }
    }
    parsed
}

pub fn result_analysis(task_id: i32, machine_uuid: &str) -> AtuneResult<()> {
    let log = runresultdao::get_result_by_task_id_and_uuid(task_id, machine_uuid, COMMAND_TYPE_TUNE)?;
    let parsed = parse_tuning_log(&log);
    let tuning_result = TuningResults {
        task_id,
        machine_uuid: machine_uuid.to_string(),
        tuning_result: json_to_string(&parsed.iterations),
        final_optimization_result: json_to_string(&parsed.final_optimization),
        final_evaluation_value: json_to_string(&parsed.final_evaluation),
        baseline_performance: json_to_string(&parsed.baseline),
        ..TuningResults::default()
    };
    if analysis_dao::is_exist_result_analysis(task_id, machine_uuid)? {
        analysis_dao::update_result_analysis(task_id, machine_uuid, &tuning_result)?;
    } else {
        analysis_dao::save_result_analysis(&tuning_result)?;
    }
    Ok(())
}

pub fn get_result_analysis(task_id: &str, machine_uuid: &str) -> AtuneResult<Value> {
    let row = analysis_dao::get_result_analysis(task_id, machine_uuid)?;
    let mut map = Map::new();
    map.insert("id".to_string(), serde_json::json!(row.id));
    map.insert("task_id".to_string(), serde_json::json!(row.task_id));
    map.insert("machine_uuid".to_string(), serde_json::json!(row.machine_uuid));
    map.insert("tuning_result".to_string(), json_string_to_object(&row.tuning_result));
    map.insert("final_optimization_result".to_string(), json_string_to_object(&row.final_optimization_result));
    map.insert("final_evaluation_value".to_string(), json_string_to_object(&row.final_evaluation_value));
    map.insert("baseline_performance".to_string(), json_string_to_object(&row.baseline_performance));
    Ok(Value::Object(map))
}

pub fn extract_key_value(input: &str) -> HashMap<String, String> {
    let mut result = HashMap::new();
    for caps in RE_KEY_VALUE.captures_iter(input) {
        if let (Some(key), Some(value)) = (caps.get(1), caps.get(2)) {
            result.insert(key.as_str().to_string(), value.as_str().to_string());
        }
    }
    result
}

pub fn json_string_to_object(input: &str) -> Value {
    serde_json::from_str(input).unwrap_or(Value::Null)
}

pub fn json_to_string<T: Serialize>(input: &T) -> String {
    serde_json::to_string(input).unwrap_or_default()
}

fn to_value<T: Serialize>(input: T) -> Value {
    serde_json::to_value(input).unwrap_or(Value::Null)
}
