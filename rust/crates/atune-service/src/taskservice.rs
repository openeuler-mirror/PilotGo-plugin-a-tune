//! 对应 server/service/taskservice.go。
use std::collections::HashMap;

use atune_common::error::{AtuneError, AtuneResult};
use atune_common::pagination::PaginationQ;
use atune_common::time::now_string;
use atune_dao::{runresultdao, taskdao};
use atune_model::{RunResult, TaskCommand, Tasks};
use atune_plugin::{global_client, Batch};

use crate::commands::*;
use crate::resultanalysis::result_analysis;
use crate::resultservice::*;

pub async fn run_task(
