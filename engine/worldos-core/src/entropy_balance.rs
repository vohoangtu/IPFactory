//! Cân bằng entropy của một zone.
//!
//! Trước P2, entropy có ĐÚNG MỘT nguồn vô điều kiện (`ENTROPY_DRIFT_PER_TICK = +0.003`,
//! `systems/local_update.rs:59`) và MỌI sink đều có điều kiện (Ruler macro-agent, boost
//! bùng nổ trí tuệ, hệ số `order` của vật liệu). Zone không có Ruler chỉ đi lên:
//! `+0.003 × 2000 = +6.0` trên thang `[0,1]`, nên nó ghim ở trần 1.0 từ khoảng tick 330.
//!
//! P1 đã thử một số hạng tiêu tán `k·x·H` và ĐO được hai chế độ, cả hai thoái hoá:
//! `k = 0.03` ghim 0.9985, `k = 0.15` sụp về sàn 0.008. Không có cửa sổ ở giữa vì `k·x·H`
//! tuyến tính theo `x` nên không có gì chặn nó khi `x` tăng.
//!
//! Dạng ở đây khác ở chỗ `order` bị **clamp vào `[0,1]`**, nên với mọi giá trị
//! `structured_mass` có thể xảy ra:
//!
//! ```text
//! λᵢ  ∈ [λ_base ,  λ_base·(1 + κ)]
//! H*ᵢ ∈ [drift/(λ_base·(1+κ)) ,  drift/λ_base]
//! ```
//!
//! Cả hai đầu đều nội miễn `λ_base > drift`. Đó là cận chính xác, không phải quan sát.
//! Lưới đo hệ ghép `(H, x)`: docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md

use crate::zone_params::ZoneParams;

/// Mức tổ chức của zone, chuẩn hoá và clamp vào `[0,1]`.
///
/// Clamp là thứ chặn loop gain — bỏ nó đi là quay lại đúng chế độ hỏng của P1.
pub fn order_of(structured_mass: f64, base_mass: f64) -> f64 {
    (structured_mass / (base_mass + 1e-6)).clamp(0.0, 1.0)
}

/// Tốc độ sink hiệu dụng của một zone: `λ_base · (1 + κ · order)`.
pub fn sink_rate(zp: &ZoneParams, order: f64) -> f64 {
    zp.sink_rate * (1.0 + zp.order_coupling * order.clamp(0.0, 1.0))
}

/// Một bước cân bằng: `H' = clamp(H + drift − λ·H, 0, 1)`.
///
/// KHÔNG có sàn cứng ở đây. `local_update.rs:61` từng ép
/// `entropy.max(ENTROPY_DRIFT_PER_TICK)` — đó chính là "sàn drift 0.008" mà chế độ
/// `k = 0.15` của P1 rơi vào, và nó che mất việc entropy đã sụp.
pub fn next_entropy(current: f64, sink_rate: f64, drift: f64) -> f64 {
    (current + drift - sink_rate * current).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::KernelGenome;
    use crate::zone_params::ZoneParams;

    fn genome_with_sink(lambda: f64, kappa: f64) -> KernelGenome {
        KernelGenome {
            entropy_sink_rate: lambda,
            entropy_order_coupling: kappa,
            ..Default::default()
        }
    }

    /// Cân bằng đóng dạng: H* = drift / lambda. Kiểm bằng cách chạy tới hội tụ.
    #[test]
    fn test_equilibrium_matches_the_closed_form() {
        let lambda = 0.01;
        let drift = 0.003;
        let mut h = 0.5;
        for _ in 0..5000 {
            h = next_entropy(h, lambda, drift);
        }
        let expected = drift / lambda;
        assert!(
            (h - expected).abs() < 1e-6,
            "H* = {} lệch khỏi dạng đóng {}",
            h,
            expected
        );
    }

    /// Entropy luôn nằm trong [0, 1] với mọi đầu vào, kể cả vô lý.
    #[test]
    fn test_entropy_stays_bounded_for_extreme_inputs() {
        for &(h, lambda) in &[(0.0, 0.0), (1.0, 10.0), (0.5, -1.0), (2.0, 0.01)] {
            let out = next_entropy(h, lambda, 0.003);
            assert!(
                (0.0..=1.0).contains(&out),
                "next_entropy({}, {}) = {} ngoài [0,1]",
                h,
                lambda,
                out
            );
        }
    }

    /// order cao → sink mạnh hơn → cân bằng thấp hơn. Đây là thứ gánh
    /// test_entropy_separates_organised_from_ragged_zones.
    #[test]
    fn test_more_order_gives_a_stronger_sink() {
        let g = genome_with_sink(0.008, 3.0);
        let zp = ZoneParams::derive(&g, 42, 0);
        assert!(
            sink_rate(&zp, 1.0) > sink_rate(&zp, 0.0),
            "kappa không làm tổ chức tăng sink"
        );
    }

    /// order bị clamp: structured_mass vượt base_mass không làm sink phân kỳ.
    /// Đây chính là cận chính xác thay cho tanh — xem spec §3.3.
    #[test]
    fn test_sink_rate_is_bounded_however_large_order_gets() {
        let g = genome_with_sink(0.008, 3.0);
        let zp = ZoneParams::derive(&g, 42, 0);
        let ceiling = zp.sink_rate * (1.0 + g.entropy_order_coupling);
        for order in [0.0, 0.5, 1.0, 5.0, 1e6] {
            let r = sink_rate(&zp, order);
            assert!(
                r <= ceiling + 1e-12,
                "order {} cho sink {} vượt trần {}",
                order,
                r,
                ceiling
            );
        }
    }

    /// Sink tắt (lambda = 0) phải giữ nguyên hành vi cũ: chỉ có drift.
    #[test]
    fn test_zero_sink_rate_reproduces_pure_drift() {
        let h = next_entropy(0.5, 0.0, 0.003);
        assert!((h - 0.503).abs() < 1e-12, "sink tắt mà entropy vẫn đổi khác: {}", h);
    }
}
