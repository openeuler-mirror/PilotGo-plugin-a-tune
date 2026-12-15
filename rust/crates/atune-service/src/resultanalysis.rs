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
