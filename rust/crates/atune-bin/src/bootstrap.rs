//! 启动阶段的各项初始化，逐一对应 main.go 中的调用。
use atune_common::error::{AtuneError, AtuneResult};
use atune_config::server::ServerConfig;
use atune_config::{defaults, env, loader};
use atune_plugin::client::{set_global_client, PluginClient};
use atune_plugin::registry::{RegistryOptions, ServiceRegistrar};
use atune_service::{get_extentions, get_permissions, get_tags};

/// 加载配置文件并写入全局配置。
pub fn init_config(path: &str) -> AtuneResult<ServerConfig> {
    let cfg = if path.is_empty() {
        loader::init()?;
        loader::config()
    } else {
        let cfg = loader::read_config(path)?;
        loader::set_config(cfg.clone());
        cfg
    };
    Ok(env::apply_env(cfg))
}

/// 如果命令行覆盖了地址，则替换配置中的 HTTP 地址。
pub fn override_addr(mut cfg: ServerConfig, addr: Option<&str>) -> ServerConfig {
    if let Some(addr) = addr {
        cfg.http_server.addr = addr.to_string();
    }
    cfg
}

/// 初始化日志。
pub fn init_logger(cfg: &ServerConfig) -> AtuneResult<()> {
    atune_common::logger::init(&cfg.log.level).map_err(AtuneError::config)
}

/// 初始化 MySQL 数据库。
pub fn init_db(cfg: &ServerConfig) -> AtuneResult<()> {
    atune_db::mysqldb_init(&cfg.mysql)
}

/// 构造 etcd 注册参数，附带扩展点与权限。
pub fn registry_options(cfg: &ServerConfig) -> RegistryOptions {
    RegistryOptions {
        endpoints: cfg.etcd.endpoints.clone(),
        service_addr: cfg.http_server.addr.clone(),
        service_name: cfg.etcd.service_name.clone(),
        version: cfg.etcd.version.clone(),
        menu_name: cfg.etcd.menu_name.clone(),
        icon: cfg.etcd.icon.clone(),
        dial_timeout: cfg.etcd.dial_timeout,
        extentions: get_extentions(),
        permissions: get_permissions(),
    }
}

/// 注册服务到 etcd。
pub fn register_service(cfg: &ServerConfig) -> AtuneResult<ServiceRegistrar> {
    let registrar = ServiceRegistrar::new(registry_options(cfg))?;
    registrar.register()?;
    Ok(registrar)
}

/// 创建插件客户端并写入全局。
pub fn init_client(cfg: &ServerConfig) -> AtuneResult<PluginClient> {
    let client = PluginClient::new(cfg.etcd.service_name.clone(), "etcd")?;
    set_global_client(client.clone());
    Ok(client)
}

/// 注册标签回调并拉取标签。
pub fn init_tags() {
    get_tags();
}

/// 在缺失配置时使用的默认配置。
pub fn fallback_config() -> ServerConfig {
    defaults::server_config()
}
