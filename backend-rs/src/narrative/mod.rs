//! Webhook và proxy của Narrative Loom.
//! Proxy chỉ chuyển tiếp request đã đăng nhập. Nó không tự gọi mô hình.

mod proxy;
mod webhook;

pub use proxy::forward;
pub use webhook::receive;
