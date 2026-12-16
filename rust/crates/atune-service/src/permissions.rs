//! 对应 server/service/permissions.go。
use atune_plugin::Permission;

pub fn get_permissions() -> Vec<Permission> {
    vec![
        Permission::new("atune_operate", "button"),
        Permission::new("atune", "menu"),
        Permission::new("plugin.atune.agent", "install"),
        Permission::new("plugin.atune.agent", "uninstall"),
    ]
}
