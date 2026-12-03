//! Webhook và proxy của Narrative Loom.
//! Proxy chỉ chuyển tiếp request đã đăng nhập. Nó không tự gọi mô hình.

mod loom_read;
mod proxy;
mod webhook;

pub use loom_read::{character, chronicles, omen, world_snapshot};

pub use proxy::forward;
pub use webhook::receive;
