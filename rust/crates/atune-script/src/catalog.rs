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
    ("tidb", "auto_run.sh", ScriptKind::Manage, "tidb/auto_run.sh", "/usr/bin/bash", "一键启动 tidb 并执行压测", "sh auto_run.sh"),
    ("tidb", "config.sh", ScriptKind::Config, "tidb/config.sh", "/usr/bin/bash", "生成 tikv 与 tidb 参数配置", "cp ./tikv_config_base.toml ./tikv_config.toml"),
    ("tidb", "start_tidb.sh", ScriptKind::Manage, "tidb/start_tidb.sh", "/usr/bin/bash", "启动 tidb 集群", "sh start_tidb.sh"),
    ("tidb", "stop_tidb.sh", ScriptKind::Manage, "tidb/stop_tidb.sh", "/usr/bin/bash", "停止 tidb 集群", "sh stop_tidb.sh"),
    ("tidb", "install-tidb.sh", ScriptKind::Install, "tidb/install-tidb.sh", "/usr/bin/bash", "安装 tiup 与 tidb 组件", "tiup cluster deploy tidb-test v6.5.0 topology.yaml"),
    ("tidb", "install-sysbench.sh", ScriptKind::Install, "tidb/install-sysbench.sh", "/usr/bin/bash", "安装 sysbench", "yum install -y sysbench"),
    ("tidb", "tidb.sh", ScriptKind::Config, "tidb/tidb.sh", "/usr/bin/bash", "把 tikv 参数写入 source_data.ini", "echo \"server__grpc-concurrency=5\" >> $SOURCE_DATA_PATH"),
    ("spark", "spark_hibench_template.sh", ScriptKind::Benchmark, "spark/spark_hibench_template/spark_hibench_template.sh", "/usr/bin/bash", "基于 HiBench 压测 spark", "sed \"s/^hibench.yarn.executor.num.*/hibench.yarn.executor.num\\t$num_executors/\" -i /apps/HiBench/conf/spark.conf"),
    ("spark", "spark_hibench_template/prepare.sh", ScriptKind::Prepare, "spark/spark_hibench_template/prepare.sh", "/usr/bin/bash", "准备 HiBench 压测环境", "sh prepare.sh"),
    ("spark", "spark_hibench.sh", ScriptKind::Benchmark, "spark/spark_auto_deployment_and_tuning/spark_hibench.sh", "/usr/bin/bash", "自动部署后执行 HiBench", "sh spark_hibench.sh"),
    ("spark", "install_hibench.sh", ScriptKind::Install, "spark/spark_auto_deployment_and_tuning/install_hibench.sh", "/usr/bin/bash", "安装 HiBench", "wget https://github.com/intel-hadoop/HiBench/archive/master.zip"),
    ("spark", "install_spark.sh", ScriptKind::Install, "spark/spark_auto_deployment_and_tuning/install_spark.sh", "/usr/bin/bash", "安装 spark", "tar -xzvf spark-3.3.0-bin-hadoop3.tgz"),
    ("spark", "run_env.sh", ScriptKind::Config, "spark/run_env.sh", "/usr/bin/bash", "设置 spark 运行时环境变量", "export SPARK_HOME=/opt/spark"),
    ("go_gc", "prepare.sh", ScriptKind::Prepare, "go_gc/prepare.sh", "/bin/sh", "准备 go gc 调优环境", "cp go_gc_server.yaml /etc/atuned/tuning/"),
    ("go_gc", "go_gc.sh", ScriptKind::Benchmark, "go_gc/go_gc.sh", "/bin/sh", "以指定迭代次数执行 go benchmark", "go test crypto/ecdsa -run=Bench -benchmem -bench=BenchmarkSignP256"),
