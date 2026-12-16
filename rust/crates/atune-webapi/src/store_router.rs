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
