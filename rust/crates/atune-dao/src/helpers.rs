//! DAO 公共辅助函数：分页切片、模糊匹配与时间。
use atune_common::pagination::PaginationQ;
use atune_common::time::now_string;

pub fn paginate<T: Clone>(items: &[T], query: &PaginationQ) -> Vec<T> {
    let query = query.clone().normalize();
    let offset = query.offset().min(items.len());
    let end = (offset + query.limit()).min(items.len());
    items[offset..end].to_vec()
}

pub fn like(value: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    value.to_lowercase().contains(&needle.to_lowercase())
}

pub fn hits_any(values: &[&str], needle: &str) -> bool {
    values.iter().any(|value| like(value, needle))
}

pub fn now() -> String {
    now_string()
}

pub fn page_total<T>(items: &[T]) -> i64 {
    items.len() as i64
}
