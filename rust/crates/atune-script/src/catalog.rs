//! 全部脚本条目的清单一览，覆盖 server/template/template 下所有 .sh。
use once_cell::sync::Lazy;

use crate::model::{ScriptEntry, ScriptKind};

/// 静态脚本清单，等价于原仓库中散落在模板目录里的 shell 文件。
static CATALOG_TEXT: &[(&str, &str, ScriptKind, &str, &str, &str, &str)] = &[
    ("gcc_compile", "prepare.sh", ScriptKind::Prepare, "gcc_compile/prepare.sh", "/bin/sh", "准备 gcc 编译调优所需环境", "cp gcc_compile_server.yaml /etc/atuned/tuning/"),
    ("gcc_compile", "gcc_compile.sh", ScriptKind::Benchmark, "gcc_compile/gcc_compile.sh", "/bin/sh", "使用不同优化选项编译以测量耗时", "gcc -O0 -o test test.c"),
    ("mysql_sysbench", "prepare.sh", ScriptKind::Prepare, "mysql_sysbench/prepare.sh", "/bin/sh", "准备 sysbench 与 MySQL 服务", "sysbench --version"),
    ("mysql_sysbench", "mysql_sysbench_benchmark.sh", ScriptKind::Benchmark, "mysql_sysbench/mysql_sysbench_benchmark.sh", "/bin/sh", "oltp_read_write 压测 MySQL", "sysbench --config-file=sysbench_config.cfg oltp_read_write --time=300 run"),
    ("compress", "prepare.sh", ScriptKind::Prepare, "compress/prepare.sh", "/usr/bin/bash", "解压 enwik8 语料用于压缩测试", "unzip enwik8.zip"),
    ("compress_Except_example", "prepare.sh", ScriptKind::Prepare, "compress_Except_example/prepare.sh", "/usr/bin/bash", "compress 模板的例外示例准备脚本", "unzip enwik8.zip"),
    ("tidb", "prepare.sh", ScriptKind::Prepare, "tidb/prepare.sh", "/usr/bin/bash", "复制 tidb 配置与调优 yaml", "cp ./tidb_server.yaml /etc/atuned/tuning/"),
    ("tidb", "prepare_data.sh", ScriptKind::Prepare, "tidb/prepare_data.sh", "/usr/bin/bash", "准备 sysbench 测试数据", "sysbench --config-file=sysbench_config.cfg oltp_read_write prepare"),
