//! 各调优对象的注意事项，原样保留 Go 模板中的提示文案。

pub const FFMPEG_NOTE: &str = "请先找一个测试视频将其命名为test.flv(基本参数,41m34s,640x352,flv,83.6MB,视频编码AVC1,音频编码AAC)，并将其放在/tmp/tune/ffmpeg目录下";
pub const FIO_NOTE: &str = "请注意prepare.sh的使用方法: sh prepare.sh [test_path] [test_disk]";
pub const IOZONE_NOTE: &str = "请注意prepare.sh的使用方法: sh prepare.sh [test_path] [diskname]";
pub const KAFKA_NOTE: &str = "使用kafka atune之前, 请先配置好kafka环境";
pub const MARIADB_NOTE: &str = "请注意prepare.sh的使用方法: sh prepare.sh [迭代次数, 默认25]";
pub const MYSQL_SYSBENCH_NOTE: &str = "1,根据指南安装mysql: https://blog.csdn.net/weixin_43214408/article/details/116895091 \n 2,根据指南安装sysbench: https://blog.csdn.net/weixin_43214408/article/details/116898751";
pub const NGINX_NOTE: &str = "nginx长连接:【调优指令】atune-adm tuning --project nginx_http_long --detail nginx_http_long_client.yaml【恢复环境】atune-adm tuning --restore --project nginx_http_long";
pub const OPEN_GAUSS_NOTE: &str = "请先安装openGauss和benchmarksql-5.0 \n openGauss安装指南: https://docs.opengauss.org/zh/docs/2.1.0/docs/installation/installation.html \n benchmarksql-5.0下载地址: https://udomain.dl.sourceforge.net/project/benchmarksql/benchmarksql-5.0.zip";
pub const REDIS_NOTE: &str = "若要启动基准测试, 在调优前先进入调优工作目录/tmp/tune/redis执行“sh redis_benchmark.sh”,本地主机将访问基准测试主机并触发它。基准测试主机将在基准测试之后将日志文件传输到localhost。";
pub const SPARK_NOTE: &str = "调优步骤均在run_env.sh完成, 执行该脚本可完成环境的部署和调优测试";
pub const TIDB_NOTE: &str = "如果目标机器是第一次使用tidb调优, 请为目标机器准备好测试环境, 详情请查看 https://gitee.com/openeuler/A-Tune/blob/master/examples/tuning/tidb/README";
pub const TOMCAT_NOTE: &str = "注意prepare.sh的使用方法, sh prepare.sh [tomcat 目录名称], 默认是tomcat_root";

pub fn note_of(name: &str) -> Option<&'static str> {
    match name {
        "ffmpeg" => Some(FFMPEG_NOTE),
        "fio" => Some(FIO_NOTE),
        "iozone" => Some(IOZONE_NOTE),
        "kafka" => Some(KAFKA_NOTE),
        "mariadb" => Some(MARIADB_NOTE),
        "mysql_sysbench" => Some(MYSQL_SYSBENCH_NOTE),
        "nginx" => Some(NGINX_NOTE),
        "openGauss" => Some(OPEN_GAUSS_NOTE),
        "redis" => Some(REDIS_NOTE),
        "spark" => Some(SPARK_NOTE),
        "tidb" => Some(TIDB_NOTE),
        "tomcat" => Some(TOMCAT_NOTE),
        _ => None,
    }
}
