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
    ("nginx", "prepare.sh", ScriptKind::Prepare, "nginx/prepare.sh", "/bin/sh", "准备 httpress 与 nginx", "cp nginx_server.yaml /etc/atuned/tuning/"),
    ("nginx", "nginx_benchmark.sh", ScriptKind::Benchmark, "nginx/nginx_benchmark.sh", "/bin/sh", "使用 httpress 压测 nginx", "httpress -n 1000000 -c 512 -t 7 -k http://localhost:80"),
    ("fio", "prepare.sh", ScriptKind::Prepare, "fio/prepare.sh", "/bin/sh", "准备 fio 压测磁盘", "cp fio_server.yaml /etc/atuned/tuning/"),
    ("fio", "fio-test.sh", ScriptKind::Benchmark, "fio/fio-test.sh", "/bin/sh", "按读写模式压测块设备", "fio -ioengine=psync -time_based=1 -rw=$RW -size=$SIZE -numjobs=$NUMJOBS"),
    ("iozone", "prepare.sh", ScriptKind::Prepare, "iozone/prepare.sh", "/bin/sh", "准备 iozone 文件系统测试", "cp iozone_server.yaml /etc/atuned/tuning/"),
    ("iozone", "iozone-test.sh", ScriptKind::Benchmark, "iozone/iozone-test.sh", "/bin/sh", "测量文件系统读写性能", "iozone $RW_MODE -s $FILESIZE -r $BLOCKSIZE -f $FILENAME -Rb result.xls"),
    ("openGauss", "prepare.sh", ScriptKind::Prepare, "openGauss/prepare.sh", "/bin/sh", "准备 openGauss 压测环境", "cp openGauss_server.yaml /etc/atuned/tuning/"),
    ("openGauss", "openGauss_benchmark.sh", ScriptKind::Benchmark, "openGauss/openGauss_benchmark.sh", "/bin/sh", "执行 openGauss benchmark", "./runBenchmark.sh props.opengauss"),
    ("key_parameters_select", "prepare.sh", ScriptKind::Prepare, "key_parameters_select/prepare.sh", "/usr/bin/bash", "准备关键参数选择模板", "cp key_parameters_select_server.yaml /etc/atuned/tuning/"),
    ("key_parameters_select_variant", "prepare.sh", ScriptKind::Prepare, "key_parameters_select_variant/prepare.sh", "/usr/bin/bash", "关键参数选择变体的准备脚本", "cp key_parameters_select_variant_server.yaml /etc/atuned/tuning/"),
    ("kafka", "prepare.sh", ScriptKind::Prepare, "kafka/prepare.sh", "/usr/bin/bash", "准备 kafka 压测客户端与服务端", "cp kafka_server.yaml /etc/atuned/tuning/"),
    ("kafka", "manager.sh", ScriptKind::Manage, "kafka/manager.sh", "/usr/bin/bash", "启停 kafka 与 zookeeper 并管理 topic", "task_manager --start"),
    ("kafka", "launcher_on_server.sh", ScriptKind::Benchmark, "kafka/launcher_on_server.sh", "/usr/bin/bash", "在服务端触发客户端压测", "ssh root@$KAFKA_CLIENT_IP -t /usr/bin/bash /root/benchmark_on_client.sh"),
    ("kafka", "benchmark_on_client.sh", ScriptKind::Benchmark, "kafka/benchmark_on_client.sh", "/usr/bin/bash", "在客户端执行 kafka 压测", "kafka-producer-perf-test.sh --topic kafka-benchmark"),
    ("ffmpeg", "prepare.sh", ScriptKind::Prepare, "ffmpeg/prepare.sh", "/bin/sh", "准备 ffmpeg 转码测试素材", "cp ffmpeg_server.yaml /etc/atuned/tuning/"),
    ("ffmpeg", "ffmpeg_benchmark.sh", ScriptKind::Benchmark, "ffmpeg/ffmpeg_benchmark.sh", "/bin/sh", "测量 ffmpeg 转码性能", "ffmpeg -i test00.flv -b:v 200000 -threads 4 -c:v libx264 output.mp4"),
    ("tensorflow_train", "prepare.sh", ScriptKind::Prepare, "tensorflow_train/prepare.sh", "/usr/bin/bash", "安装 tensorflow 并下载数据集", "pip3 install tensorflow -i https://pypi.tuna.tsinghua.edu.cn/simple"),
    ("memcached", "prepare.sh", ScriptKind::Prepare, "memcached/prepare.sh", "/usr/bin/bash", "准备 memcached 压测环境", "cp memcached_server.yaml /etc/atuned/tuning/"),
    ("memcached", "install_memaslap.sh", ScriptKind::Install, "memcached/install_memaslap.sh", "/usr/bin/bash", "安装 libmemcached 与 memaslap", "yum install -y libmemcached"),
    ("memcached", "memcached_memaslap_benchmark.sh", ScriptKind::Benchmark, "memcached/memcached_memaslap_benchmark.sh", "/usr/bin/bash", "使用 memaslap 压测 memcached", "memaslap -s $local_memcached_ip:11211 -T 4 -c 768 -t 30s"),
    ("graphicsmagick", "prepare.sh", ScriptKind::Prepare, "graphicsmagick/prepare.sh", "/bin/sh", "准备 graphicsmagick 图片素材", "cp graphicsmagick_server.yaml /etc/atuned/tuning/"),
    ("graphicsmagick", "gm_benchmark.sh", ScriptKind::Benchmark, "graphicsmagick/gm_benchmark.sh", "/bin/sh", "测量 gm 图片缩放性能", "gm benchmark convert test00.jpg -size 100x100 -resize 50% output00.jpg"),
    ("tomcat", "prepare.sh", ScriptKind::Prepare, "tomcat/prepare.sh", "/bin/sh", "准备 tomcat 压测环境", "cp tomcat_server.yaml /etc/atuned/tuning/"),
    ("tomcat", "tomcat_benchmark.sh", ScriptKind::Benchmark, "tomcat/tomcat_benchmark.sh", "/bin/sh", "使用 ab 压测 tomcat", "ab -n 800000 http://localhost:8080/"),
    ("mariadb", "prepare.sh", ScriptKind::Prepare, "mariadb/prepare.sh", "/bin/sh", "准备 mariadb tpcc 压测", "cp mariadb_server.yaml /etc/atuned/tuning/"),
    ("mariadb", "mariadb_benchmark.sh", ScriptKind::Benchmark, "mariadb/mariadb_benchmark.sh", "/bin/sh", "执行 tpcc 压测 mariadb", "tpcc_start -h 127.0.0.1 -P 3306 -d tpcctest -u root -w $warehouses -c 5 -r 60 -l 300"),
    ("memory", "prepare.sh", ScriptKind::Prepare, "memory/prepare.sh", "/usr/bin/bash", "准备 stream 内存带宽测试", "wget http://www.cs.virginia.edu/stream/FTP/Code/stream.c"),
    ("redis", "prepare.sh", ScriptKind::Prepare, "redis/prepare.sh", "/usr/bin/bash", "准备 redis 压测节点", "cp redis_server.yaml /etc/atuned/tuning/"),
    ("redis", "redis_benchmark.sh", ScriptKind::Benchmark, "redis/redis_benchmark.sh", "/usr/bin/bash", "远程执行 redis 压测", "ssh root@$redis_benchmark_ip -t /usr/bin/python3 /root/benchmark.py"),
];

/// 全部脚本条目。
pub fn catalog() -> Vec<ScriptEntry> {
    CATALOG_TEXT
        .iter()
        .map(|item| ScriptEntry::new(item.0, item.1, item.2, item.3, item.4, item.5, item.6))
        .collect()
}

/// 按脚本角色过滤。
pub fn catalog_by_kind(kind: ScriptKind) -> Vec<ScriptEntry> {
    catalog().into_iter().filter(|entry| entry.kind == kind).collect()
}

/// 按调优对象过滤。
pub fn catalog_by_project(project: &str) -> Vec<ScriptEntry> {
    catalog()
        .into_iter()
        .filter(|entry| entry.project == project)
        .collect()
}

/// 按调优对象与文件名精确查找。
pub fn find_script(project: &str, name: &str) -> Option<ScriptEntry> {
    catalog()
        .into_iter()
        .find(|entry| entry.project == project && entry.name == name)
}

/// 调优对象名称集合，去重后保持原始顺序。
pub fn project_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for entry in catalog() {
        if !names.contains(&entry.project) {
            names.push(entry.project);
        }
    }
    names
}

/// 惰性缓存的清单，避免每次调用都重建向量。
pub static SCRIPT_CATALOG: Lazy<Vec<ScriptEntry>> = Lazy::new(catalog);
