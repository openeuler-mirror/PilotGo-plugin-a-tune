//! 命令行参数，使用 clap 4 定义。
use clap::Parser;

/// a-tune 插件启动参数。
#[derive(Parser, Debug, Clone)]
#[command(name = "PilotGo-plugin-a-tune", version, about = "PilotGo a-tune 插件")]
pub struct Cli {
    /// 配置文件路径，默认读取当前目录下的 config.yml。
    #[arg(short = 'c', long = "config", default_value = "./config.yml")]
    pub config: String,

    /// 覆盖配置中的 HTTP 监听地址。
    #[arg(short = 'a', long = "addr")]
    pub addr: Option<String>,

    /// 跳过 etcd 服务注册，便于本地调试。
    #[arg(long = "no-etcd", default_value_t = false)]
    pub no_etcd: bool,

    /// 只做初始化检查，不启动 HTTP 服务。
    #[arg(long = "check", default_value_t = false)]
    pub check: bool,
}

impl Cli {
    /// 解析进程启动参数。
    pub fn parse_args() -> Self {
        Self::parse()
    }

    /// 返回生效的配置文件路径。
    pub fn config_path(&self) -> &str {
        self.config.as_str()
    }
}
