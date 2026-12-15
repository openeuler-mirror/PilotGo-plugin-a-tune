//! 命令行参数，使用 clap 4 定义。
use clap::Parser;

/// a-tune 插件启动参数。
#[derive(Parser, Debug, Clone)]
#[command(name = "PilotGo-plugin-a-tune", version, about = "PilotGo a-tune 插件")]
pub struct Cli {
    /// 配置文件路径，默认读取当前目录下的 config.yml。
    #[arg(short = 'c', long = "config", default_value = "./config.yml")]
