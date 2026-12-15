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
