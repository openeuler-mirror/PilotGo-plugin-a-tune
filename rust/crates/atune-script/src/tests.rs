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
fn every_entry_has_project_and_path() {
    for entry in catalog() {
        assert!(!entry.project.is_empty());
        assert!(!entry.path.is_empty());
        assert!(entry.path.contains('/'));
    }
}

#[test]
fn prepare_scripts_are_classified() {
    let prepares = catalog_by_kind(ScriptKind::Prepare);
    assert!(!prepares.is_empty());
    assert!(prepares.iter().all(|entry| entry.is_prepare()));
}

#[test]
fn benchmark_scripts_are_classified() {
    let benchmarks = catalog_by_kind(ScriptKind::Benchmark);
    assert!(!benchmarks.is_empty());
    assert!(benchmarks.iter().all(|entry| entry.is_benchmark()));
}

#[test]
fn find_nginx_benchmark() {
    let entry = find_script("nginx", "nginx_benchmark.sh").expect("nginx benchmark 必须存在");
    assert_eq!(entry.kind, ScriptKind::Benchmark);
    assert!(entry.command.contains("httpress"));
}

#[test]
fn project_names_are_unique() {
    let names = project_names();
    let mut dedup = names.clone();
    dedup.sort();
    dedup.dedup();
    assert_eq!(names.len(), dedup.len());
}

#[test]
fn render_replaces_placeholders() {
    let vars = sysbench_vars(10, 10000);
    let out = render("tables={tables} size={table_size}", &vars);
    assert_eq!(out, "tables=10 size=10000");
}

#[test]
fn prepare_placeholder_is_replaced() {
    let out = apply_prepare_replacements(PREPARE_PLACEHOLDER, "/opt/spark");
    assert_eq!(out, "/opt/spark");
}

#[test]
fn service_unit_matches_original() {
    let unit = service_unit();
    assert_eq!(unit.description, "PilotGo plugin a-tune");
    assert_eq!(unit.restart, "always");
    assert!(service_unit_text().contains("ExecStart="));
}
