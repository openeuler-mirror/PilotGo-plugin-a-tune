//! 对应 web/src/store/router.ts。
#[derive(Debug, Clone, Default)]
pub struct RouterStore {
    pub route: String,
}

impl RouterStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_current_route(&mut self, route: &str) {
        self.route = route.to_string();
    }

    pub fn current_route(&self) -> &str {
        self.route.as_str()
    }

    pub fn show_route(&self, path: &str, needle: &str) -> bool {
        path.contains(needle)
    }

    pub fn is_detail(&self) -> bool {
        self.show_route(&self.route, "detail")
    }
}
