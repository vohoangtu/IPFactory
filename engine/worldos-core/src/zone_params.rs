//! Tham số genome biến thiên theo từng vùng.
//!
//! `KernelGenome` là một vector duy nhất cho cả vũ trụ, nên mọi zone có cùng động lực
//! học vi mô. Kết hợp với khuếch tán (vốn là ánh xạ co về hằng số), hệ hội tụ về đồng
//! nhất và mọi zone kể cùng một câu chuyện.
//!
//! Module này cho mỗi zone một biến thể riêng, dẫn tất định từ `(world_seed, zone_id)`.
//! Không thêm trạng thái nào phải lưu — tái tạo được bất cứ lúc nào.

use crate::rng::{rng_unit, STREAM_ZONE_PARAM};
use crate::types::KernelGenome;

// Trước P2, biên độ biến thiên là `const PARAM_SPREAD: f64 = 0.5` đọc thẳng trong
// `derive()`. P2 nâng nó thành `genome.param_spread` và để lại `DEFAULT_PARAM_SPREAD` làm
// nguồn của `serde(default)` bên `types.rs`. Vòng review cuối xoá hằng đó: theo quyết định
// của chủ dự án, khoá genome thiếu nhận giá trị ĐÃ HIỆU CHUẨN chứ không phải hằng tiền-P2,
// nên `KernelGenome::default()` là nguồn duy nhất và hằng này không còn ai đọc.
//
// Doc cũ ở đây tự quảng cáo một guard: "đổi hằng này thì
// `genome_tests::test_new_dimensions_default_to_the_constants_they_replace` đỏ". Test đó đã
// bị đổi tên VÀ đảo chiều (`assert_ne!`) từ Task 9b — cái tên trong doc không còn tồn tại.
// Guard thật lúc đó nằm ở `test_legacy_genome_json_deserialises_with_defaults` (đo được:
// hạ hằng xuống 0.4 làm nó đỏ), chứ không phải test được nêu tên.

#[derive(Debug, Clone, Copy)]
pub struct ZoneParams {
    pub diffusion_rate: f64,
    pub entropy_coefficient: f64,
    /// λ_base của zone — tốc độ sink entropy nền, trước khi nhân hệ số tổ chức.
    pub sink_rate: f64,
    /// κ — sao chép từ genome, không biến thiên theo vùng (biến thiên nằm ở λ_base).
    pub order_coupling: f64,
}

impl ZoneParams {
    pub fn derive(genome: &KernelGenome, world_seed: u64, zone_id: u32) -> Self {
        // tick = 0: tham số cố định suốt vòng đời vũ trụ, không trôi theo thời gian.
        let z = zone_id as u64;
        let spread = genome.param_spread;
        let m_diff = 1.0 + (rng_unit(world_seed, 0, z, STREAM_ZONE_PARAM) * 2.0 - 1.0) * spread;
        let m_ent = 1.0
            + (rng_unit(world_seed, 0, z.wrapping_add(1 << 32), STREAM_ZONE_PARAM) * 2.0 - 1.0)
                * spread;
        // Chiều thứ ba dùng offset entity khác hẳn hai chiều trên, cùng stream.
        let m_sink = 1.0
            + (rng_unit(world_seed, 0, z.wrapping_add(2 << 32), STREAM_ZONE_PARAM) * 2.0 - 1.0)
                * spread;

        Self {
            diffusion_rate: genome.diffusion_rate * m_diff,
            entropy_coefficient: genome.entropy_coefficient * m_ent,
            sink_rate: genome.entropy_sink_rate * m_sink,
            order_coupling: genome.entropy_order_coupling,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::KernelGenome;

    #[test]
    fn test_params_are_deterministic() {
        let g = KernelGenome::default();
        let a = ZoneParams::derive(&g, 42, 7);
        let b = ZoneParams::derive(&g, 42, 7);
        assert_eq!(a.diffusion_rate, b.diffusion_rate);
        assert_eq!(a.entropy_coefficient, b.entropy_coefficient);
    }

    /// Điểm mấu chốt: hai zone khác nhau phải có tham số khác nhau.
    #[test]
    fn test_zones_get_distinct_params() {
        let g = KernelGenome::default();
        let vals: Vec<f64> = (0..8u32)
            .map(|z| ZoneParams::derive(&g, 42, z).diffusion_rate)
            .collect();
        for i in 0..vals.len() {
            for j in (i + 1)..vals.len() {
                assert!(
                    (vals[i] - vals[j]).abs() > 1e-6,
                    "zone {} và {} có cùng diffusion_rate {}", i, j, vals[i]
                );
            }
        }
    }

    /// Biến thiên phải quanh giá trị genome, trong dải `[1 - spread, 1 + spread]`.
    ///
    /// Dải lấy TỪ `g.param_spread`, không phải literal `0.5`/`1.5`. Bản cũ viết cứng
    /// `0.5`/`1.5` — đúng khi `param_spread` còn là hằng tiền-P2 `0.5`, sai từ P2 Task 2
    /// khi nó thành chiều genome thứ 8 với cận search `[0.0, 1.0]`. Hệ quả đo được
    /// (Task 9b): test cũ ĐỎ với mọi genome có `param_spread > 0.5` dù `derive()` hoàn toàn
    /// đúng, tức nó ràng buộc nhầm genome thay vì kiểm tra hàm; và với genome hiện hành
    /// (`param_spread = 0.8649`) nó khẳng định một dải HẸP HƠN dải thật `[0.135x, 1.865x]`,
    /// tức nó đỏ oan. Bản này chặt đúng ở cả hai phía cho mọi genome.
    #[test]
    fn test_params_stay_within_multiplier_band() {
        let g = KernelGenome::default();
        let lo = 1.0 - g.param_spread;
        let hi = 1.0 + g.param_spread;
        for z in 0..500u32 {
            let p = ZoneParams::derive(&g, 42, z);
            assert!(
                p.diffusion_rate >= g.diffusion_rate * lo && p.diffusion_rate <= g.diffusion_rate * hi,
                "zone {}: diffusion_rate {} ngoài dải [{}, {}]",
                z,
                p.diffusion_rate,
                g.diffusion_rate * lo,
                g.diffusion_rate * hi
            );
            assert!(
                p.entropy_coefficient >= g.entropy_coefficient * lo
                    && p.entropy_coefficient <= g.entropy_coefficient * hi,
                "zone {}: entropy_coefficient {} ngoài dải [{}, {}]",
                z,
                p.entropy_coefficient,
                g.entropy_coefficient * lo,
                g.entropy_coefficient * hi
            );
            assert!(
                p.sink_rate >= g.entropy_sink_rate * lo && p.sink_rate <= g.entropy_sink_rate * hi,
                "zone {}: sink_rate {} ngoài dải [{}, {}]",
                z,
                p.sink_rate,
                g.entropy_sink_rate * lo,
                g.entropy_sink_rate * hi
            );
        }
    }

    /// Trung bình trên nhiều zone phải hội tụ về giá trị genome — biến thiên
    /// làm đa dạng, không làm lệch hệ thống.
    #[test]
    fn test_mean_across_zones_matches_genome() {
        let g = KernelGenome::default();
        let n = 2000u32;
        let mean: f64 = (0..n)
            .map(|z| ZoneParams::derive(&g, 1, z).diffusion_rate)
            .sum::<f64>() / n as f64;
        assert!(
            (mean - g.diffusion_rate).abs() < g.diffusion_rate * 0.05,
            "trung bình {} lệch khỏi genome {}", mean, g.diffusion_rate
        );
    }

    /// Seed khác → phân bố tham số khác.
    #[test]
    fn test_different_seeds_give_different_layouts() {
        let g = KernelGenome::default();
        assert_ne!(
            ZoneParams::derive(&g, 1, 0).diffusion_rate,
            ZoneParams::derive(&g, 2, 0).diffusion_rate,
        );
    }
}
