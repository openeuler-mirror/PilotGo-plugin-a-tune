//! atune-script 单元测试。
use crate::catalog::{catalog, catalog_by_kind, find_script, project_names};
use crate::model::ScriptKind;
use crate::render::{apply_prepare_replacements, render, sysbench_vars, PREPARE_PLACEHOLDER};
use crate::service::{service_unit, service_unit_text};

#[test]
fn catalog_is_not_empty() {
    assert!(catalog().len() >= 40);
}

#[test]
