//! a-tune 插件公共基础库。
//! 对应原 Go 项目中的通用能力：错误、日志、时间、分页与统一响应。

pub mod error;
pub mod ids;
pub mod logger;
pub mod pagination;
pub mod result;
pub mod strings;
pub mod time;
pub mod version;

pub use error::{AtuneError, AtuneResult};
pub use pagination::PaginationQ;
pub use result::ApiResponse;
