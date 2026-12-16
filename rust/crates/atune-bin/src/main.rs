//! 程序入口，对应 server/main.go。
use atune_bin::cli::Cli;
use atune_bin::runtime;

#[tokio::main]
async fn main() {
    let cli = Cli::parse_args();
    if cli.check {
        if let Err(err) = runtime::validate(&cli) {
            eprintln!("config check failed: {}", err);
            std::process::exit(-1);
        }
    }
    if let Err(err) = runtime::run(cli).await {
        eprintln!("atune plugin exited with error: {}", err);
        std::process::exit(-1);
    }
}
