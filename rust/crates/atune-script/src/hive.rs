//! Hive 调优用到的内核参数脚本，对应 Hive/scripts 下 8 个 .sh。
//!
//! 这些脚本通过写入 /sys 或调用 blockdev 来调整块设备参数，属于 Config 类脚本。

/// Hive 内核参数脚本名集合。
pub const HIVE_SCRIPTS: &[&str] = &[
    "set_blockdev.sh",
    "set_read_ahead_kb.sh",
    "set_nr_requests.sh",
    "set_max_sectors_kb.sh",
    "set_rotational.sh",
    "set_rq_affinity.sh",
    "set_write_cache.sh",
    "set_queue_depth.sh",
];

/// 列举全部 Hive 参数脚本的相对路径。
pub fn script_paths() -> Vec<String> {
    HIVE_SCRIPTS
        .iter()
        .map(|name| format!("Hive/scripts/{}", name))
        .collect()
}

/// 设置预读大小，对应 set_read_ahead_kb.sh。
pub fn set_read_ahead_kb(kb: u32) -> String {
    format!("/sbin/blockdev --setra {} /dev/sdX", kb)
}

/// 设置队列深度，对应 set_queue_depth.sh。
pub fn set_queue_depth(depth: u32) -> String {
    format!("echo {} > /sys/block/sdX/device/queue_depth", depth)
}

/// 设置 nr_requests，对应 set_nr_requests.sh。
pub fn set_nr_requests(value: u32) -> String {
    format!("echo {} > /sys/block/sdX/queue/nr_requests", value)
}

/// 设置 max_sectors_kb，对应 set_max_sectors_kb.sh。
pub fn set_max_sectors_kb(value: u32) -> String {
    format!("echo {} > /sys/block/sdX/queue/max_sectors_kb", value)
}

/// 设置 rotational，对应 set_rotational.sh。
pub fn set_rotational(value: u32) -> String {
    format!("echo {} > /sys/block/sdX/queue/rotational", value)
}

/// 设置 rq_affinity，对应 set_rq_affinity.sh。
pub fn set_rq_affinity(value: u32) -> String {
    format!("echo {} > /sys/block/sdX/queue/rq_affinity", value)
}

/// 设置写缓存，对应 set_write_cache.sh。
pub fn set_write_cache(value: &str) -> String {
    format!("/sbin/blockdev --setwc {} /dev/sdX", value)
}

/// 根据脚本名返回该脚本作用说明。
pub fn describe(name: &str) -> &'static str {
    match name {
        "set_blockdev.sh" => "统一调整块设备预读",
        "set_read_ahead_kb.sh" => "调整 read_ahead_kb",
        "set_nr_requests.sh" => "调整块设备请求队列长度",
        "set_max_sectors_kb.sh" => "调整单次请求最大扇区数",
        "set_rotational.sh" => "标记设备为机械盘或固态盘",
        "set_rq_affinity.sh" => "调整请求完成亲和性",
        "set_write_cache.sh" => "开启或关闭写缓存",
        "set_queue_depth.sh" => "调整设备队列深度",
        _ => "未知 Hive 参数脚本",
    }
}
