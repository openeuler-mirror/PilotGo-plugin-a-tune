//! 调优模板单元测试。
use crate::enter_tune::{get_tune_info, prepare, restore, start_tune};
use crate::tune::registry::{all_names, count, find_entry, note_tunes};

#[test]
fn registry_contains_all_templates() {
    assert_eq!(count(), 22);
    assert_eq!(all_names().len(), 22);
    assert!(find_entry("nginx").is_some());
    assert!(find_entry("not-exist").is_none());
}

#[test]
fn every_template_has_info() {
    for name in all_names() {
        let info = get_tune_info(name);
        assert!(info.is_some(), "missing info for {}", name);
    }
}

#[test]
fn notes_are_registered() {
    assert_eq!(note_tunes().len(), 12);
    assert!(prepare("gcc_compile").is_ok());
    assert!(start_tune("gcc_compile").is_ok());
    assert!(restore("gcc_compile").is_ok());
}
