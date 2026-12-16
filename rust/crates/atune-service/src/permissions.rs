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

pub fn permission_keys() -> Vec<String> {
    get_permissions().iter().map(|item| item.key()).collect()
}

pub fn has_permission(resource: &str, operate: &str) -> bool {
    get_permissions()
        .iter()
        .any(|item| item.resource == resource && item.operate == operate)
}
