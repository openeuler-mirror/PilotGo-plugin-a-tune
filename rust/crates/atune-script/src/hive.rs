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
