//! 简单的自增 ID 与稳定键生成工具。

pub fn next_id(seq: &mut i32) -> i32 {
    *seq += 1;
    *seq
}

pub fn stable_key(input: &str) -> String {
    let mut hash: u64 = 1469598103934665603;
    for byte in input.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(1099511628211);
    }
    format!("{:016x}", hash)
}

pub fn machine_key(uuid: &str) -> String {
    format!("machine-{}", stable_key(uuid))
}

pub fn request_id(prefix: &str) -> String {
    format!("{}-{}", prefix, chrono::Local::now().timestamp_millis())
}
