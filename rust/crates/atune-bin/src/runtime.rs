//! 程序运行时编排，对应 main.go 的函数体。
use atune_common::error::{AtuneError, AtuneResult};
use atune_common::logger;

use crate::bootstrap;
use crate::cli::Cli;
use crate::shutdown;
use crate::signal::wait_for_shutdown;

/// 按原 Go 启动顺序执行全部初始化并启动 HTTP 服务。
pub async fn run(cli: Cli) -> AtuneResult<()> {
    println!("hello atune");

    let cfg = bootstrap::init_config(cli.config_path())?;
    let cfg = bootstrap::override_addr(cfg, cli.addr.as_deref());

    bootstrap::init_logger(&cfg)?;
    bootstrap::init_db(&cfg)?;

    let registrar = if cli.no_etcd {
        logger::info("skip etcd registry by cli flag");
        None
    } else {
        Some(bootstrap::register_service(&cfg)?)
    };

    bootstrap::init_client(&cfg)?;
    bootstrap::init_tags();

    if cli.check {
        logger::info("check mode finished");
        shutdown::deregister(registrar.as_ref());
        return Ok(());
    }

    serve(cfg.http_server.clone(), registrar.as_ref()).await
}

/// 同时运行 HTTP 服务与退出信号监听。
async fn serve(
    http: atune_config::server::HttpServer,
    registrar: Option<&atune_plugin::registry::ServiceRegistrar>,
) -> AtuneResult<()> {
    let server = atune_router::http_server_init(&http);
    tokio::pin!(server);

    tokio::select! {
        result = &mut server => {
            if let Err(err) = result {
                logger::error(&format!("http server init failed: {}", err));
                return Err(AtuneError::remote(err.to_string()));
            }
        }
        signal = wait_for_shutdown() => {
            let signal = signal?;
            shutdown::shutdown(registrar, signal);
        }
    }
    Ok(())
}

/// 不启动服务时，仅校验配置是否可用。
pub fn validate(cli: &Cli) -> AtuneResult<()> {
    let cfg = bootstrap::init_config(cli.config_path())?;
    if cfg.http_addr().is_empty() {
        return Err(AtuneError::config("http_server.addr 不能为空"));
    }
    Ok(())
}
