//! benchmark 脚本的封装与常见压测命令。
use crate::catalog::catalog_by_kind;
use crate::model::{ScriptEntry, ScriptKind};

/// 全部压测脚本。
pub fn benchmark_scripts() -> Vec<ScriptEntry> {
    catalog_by_kind(ScriptKind::Benchmark)
}

/// 某个调优对象的压测脚本。
pub fn benchmark_for(project: &str) -> Option<ScriptEntry> {
    benchmark_scripts().into_iter().find(|entry| entry.project == project)
}

/// 生成执行压测脚本的命令。
pub fn benchmark_command(project: &str) -> String {
    match benchmark_for(project) {
        Some(entry) => entry.executable(),
        None => format!("echo \"{} 没有 benchmark 脚本\"", project),
    }
}

/// httpress 压测 nginx 的命令，对应 nginx_benchmark.sh。
pub fn httpress(url: &str) -> String {
    format!("httpress -n 1000000 -c 512 -t 7 -k {}", url)
}

/// ab 压测 tomcat 的命令，对应 tomcat_benchmark.sh。
pub fn ab(url: &str) -> String {
    format!("ab -n 800000 {}", url)
}

/// redis 压测通过 benchmark.py 执行，对应 redis_benchmark.sh。
pub fn redis_benchmark(host: &str) -> String {
    format!("ssh root@{} -t /usr/bin/python3 /root/benchmark.py", host)
}

/// 解析压测日志中的耗时行，返回包含关键字的行集合。
pub fn extract_metric_lines(log: &str, keyword: &str) -> Vec<String> {
    log.lines()
        .filter(|line| line.contains(keyword))
        .map(|line| line.trim().to_string())
        .collect()
}
