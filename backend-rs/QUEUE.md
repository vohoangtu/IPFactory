# Hàng đợi PHP và scheduler Rust

`backend_rs_scheduler` chạy `worldos-orchestrator schedule:work`. Mỗi phút task `worldos:pulse` advance một tick cho universe `active` thuộc world `is_autonomic = true`, rồi publish `universe.pulsed` nếu `CENTRIFUGO_URL` có giá trị.

Ba bước mà `AutonomicPulseAction` của PHP còn làm (WorldRegulator, MultiverseScheduler, EvolutionarySpark) chưa nằm trong nhịp này.

## Bảng `jobs`

Laravel PHP serialize cả object vào cột `payload`. Worker Rust không giải được payload đó và không được trỏ vào bảng này.

Cách chuyển:

1. Giữ container `worker` (PHP) cho đến khi `SELECT COUNT(*) FROM jobs` bằng 0.
2. Mỗi nhịp Rust đếm bảng đó và ghi warning nếu còn hàng.
3. Việc mới (pulse) không enqueue job PHP.

Không có lệnh xóa hàng `jobs`. Xóa khi còn payload là mất việc đang chờ.
