//! RNG counter-based tất định cho toàn bộ đường chạy mô phỏng.
//!
//! Thay thế hai họ nguồn ngẫu nhiên có vấn đề:
//!   1. Hash tuyến tính kiểu `seed.wrapping_mul(31).wrapping_add(id)` — không trộn bit,
//!      nên `tick` liền nhau cho giá trị liền nhau (sóng răng cưa) và `zone_id` chỉ
//!      dịch pha vi lượng (mọi zone đồng bộ).
//!   2. `rand::random` — ngẫu nhiên thật nhưng phá vỡ tính tái lập từ seed.
//!
//! Vì counter-based (không giữ trạng thái nội tại), hàm này an toàn khi gọi song song
//! bằng rayon: kết quả chỉ phụ thuộc `(seed, tick, entity, stream)`, hoàn toàn độc lập
//! với số thread và thứ tự thực thi.
//!
//! Quy ước tham số:
//! - `seed`   — seed của thế giới (xem `WorldConfig::seed_u64`)
//! - `tick`   — tick hiện tại
//! - `entity` — định danh **bền vững** của thực thể (zone id, actor id). KHÔNG dùng
//!              chỉ số mảng: chỉ số đổi khi zone được thêm/xoá, làm mất tính tái lập.
//! - `stream` — mục đích sử dụng, lấy từ các hằng `STREAM_*` bên dưới. Hai mục đích
//!              khác nhau phải dùng stream khác nhau, nếu không chúng sẽ tương quan.

/// Bộ trộn splitmix64 (Steele, Lea & Flood 2014).
/// Avalanche đầy đủ: đổi 1 bit đầu vào lật trung bình 32 bit đầu ra.
#[inline]
pub const fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

// ── Stream: tách các mục đích dùng RNG để chúng không tương quan ──────────────
pub const STREAM_CULTURAL_INNOVATION: u64 = 1;
pub const STREAM_CULTURAL_MYTH: u64 = 2;
pub const STREAM_TECH_DISCOVERY: u64 = 3;
pub const STREAM_CASCADE_HAZARD: u64 = 4;
pub const STREAM_BLACK_SWAN: u64 = 5;
pub const STREAM_ACTOR_HUNGER_DRIFT: u64 = 6;
pub const STREAM_ACTOR_ENERGY_DRIFT: u64 = 7;
pub const STREAM_ACTOR_TECH_DISCOVERY: u64 = 8;
pub const STREAM_BREED_MUTATION: u64 = 9;
/// P1: dẫn tham số genome theo từng vùng (`zone_params.rs`). Dẫn ở tick 0 nên tham số
/// cố định suốt vòng đời vũ trụ, không trôi theo thời gian.
pub const STREAM_ZONE_PARAM: u64 = 10;
pub const STREAM_HISTORY_COLLAPSE: u64 = 11;
pub const STREAM_HISTORY_GOLDEN_AGE: u64 = 12;
pub const STREAM_CELEBRITY_THINKER: u64 = 13;
pub const STREAM_CELEBRITY_RULER: u64 = 14;
pub const STREAM_ARTIFACT: u64 = 15;
/// Sinh ID cho thực thể mới (danh nhân, cổ vật).
pub const STREAM_ENTITY_ID: u64 = 16;
// 17..20 dành cho các stream thiên tai (Task 5) theo kế hoạch gốc.
pub const STREAM_CALAMITY_PANDEMIC: u64 = 17;
pub const STREAM_CALAMITY_WAR: u64 = 18;
pub const STREAM_CALAMITY_ECO: u64 = 19;
pub const STREAM_CALAMITY_TECH: u64 = 20;
/// Khối lượng cổ vật — phải độc lập với cổng xác suất sinh cổ vật.
pub const STREAM_ARTIFACT_MASS: u64 = 21;
/// P0 fix M3: đánh giá luật DSL (`run_evaluate_rules`). Trước đây seed cho RuleVm chỉ
/// là `world_seed` trần — mọi tick seed lại y hệt, nên cổng `chance` của một luật nổ
/// hoặc không nổ CỐ ĐỊNH mãi mãi. Trộn `tick` vào seed qua stream này trước khi seed StdRng.
pub const STREAM_RULES_DSL: u64 = 22;
/// P0 fix M5: Cosmogenesis (sinh vũ trụ con tự phát, §V9). Trước đây dùng bộ đếm tất định
/// `(tick + chỉ_số_vòng_lặp) % 1000` — không trộn bit, chu kỳ CỐ ĐỊNH bất kể seed, và khoá
/// theo chỉ số mảng (`i`) thay vì zone id bền vững. Xem `cascade.rs`.
pub const STREAM_COSMOGENESIS: u64 = 23;
/// Khải lộ scar thành huyền thoại (`scar_ledger.rs`).
pub const STREAM_SCAR_REVELATION: u64 = 25;

/// Giá trị 64-bit tất định từ bốn toạ độ.
#[inline]
pub fn rng(seed: u64, tick: u64, entity: u64, stream: u64) -> u64 {
    let mut h = seed;
    h = splitmix64(h ^ splitmix64(tick));
    h = splitmix64(h ^ splitmix64(entity));
    h = splitmix64(h ^ splitmix64(stream));
    h
}

/// Giá trị đều trong `[0.0, 1.0)`.
/// Lấy 53 bit cao — đúng độ rộng mantissa của f64, nên không mất phân giải.
#[inline]
pub fn rng_unit(seed: u64, tick: u64, entity: u64, stream: u64) -> f64 {
    (rng(seed, tick, entity, stream) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// Giá trị đều trong `[-1.0, 1.0)`.
#[inline]
pub fn rng_signed(seed: u64, tick: u64, entity: u64, stream: u64) -> f64 {
    rng_unit(seed, tick, entity, stream) * 2.0 - 1.0
}

/// Biến cố Bernoulli với xác suất `p`.
#[inline]
pub fn rng_bernoulli(seed: u64, tick: u64, entity: u64, stream: u64, p: f64) -> bool {
    rng_unit(seed, tick, entity, stream) < p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Giá trị tham chiếu splitmix64 — chốt để phát hiện nếu ai đó đổi hằng số trộn.
    #[test]
    fn test_splitmix64_reference_vectors() {
        assert_eq!(splitmix64(0), 16294208416658607535);
        assert_eq!(splitmix64(1), 10451216379200822465);
    }

    #[test]
    fn test_rng_is_deterministic() {
        assert_eq!(rng(1, 0, 0, 1), rng(1, 0, 0, 1));
        assert_eq!(rng(1, 0, 0, 1), 10575126335882586723);
        assert_eq!(rng(1, 1, 0, 1), 18296813582680540377);
    }

    /// Avalanche: đổi tick đi 1 phải lật ~nửa số bit. Đây chính là thứ
    /// `seed * 31 + id` không có, và là nguyên nhân của sóng răng cưa.
    #[test]
    fn test_avalanche_between_consecutive_ticks() {
        for t in 0..64u64 {
            let a = rng(1, t, 0, 1);
            let b = rng(1, t + 1, 0, 1);
            let flipped = (a ^ b).count_ones();
            assert!(
                flipped >= 20,
                "tick {} -> {}: chỉ lật {} bit, cần >= 20",
                t, t + 1, flipped
            );
        }
    }

    #[test]
    fn test_rng_unit_in_range() {
        for t in 0..10_000u64 {
            let u = rng_unit(7, t, 3, 1);
            assert!((0.0..1.0).contains(&u), "tick {}: u = {}", t, u);
        }
    }

    /// Phân bố đều: chi-square 10 ô trên 100k mẫu.
    /// Ngưỡng 27.88 = giá trị tới hạn 9 bậc tự do ở mức 0.001.
    #[test]
    fn test_rng_unit_uniformity_chi_square() {
        let mut buckets = [0u32; 10];
        for t in 0..100_000u64 {
            let u = rng_unit(1, t, 0, 1);
            buckets[((u * 10.0) as usize).min(9)] += 1;
        }
        let expected = 10_000.0f64;
        let chi2: f64 = buckets
            .iter()
            .map(|&b| {
                let d = b as f64 - expected;
                d * d / expected
            })
            .sum();
        assert!(chi2 < 27.88, "chi2 = {} (>= 27.88 nghĩa là không đều)", chi2);
    }

    /// HỒI QUY cho phát hiện #1: hiệu giữa hai tick liên tiếp KHÔNG được là hằng số.
    /// Công thức cũ `(seed % 10000)/10000` luôn cho +0.0031.
    #[test]
    fn test_consecutive_deltas_are_not_constant() {
        let deltas: Vec<f64> = (0..64u64)
            .map(|t| rng_unit(1, t + 1, 0, 1) - rng_unit(1, t, 0, 1))
            .collect();
        let first = deltas[0];
        let all_same = deltas.iter().all(|d| (d - first).abs() < 1e-9);
        assert!(!all_same, "hiệu liên tiếp là hằng số — vẫn còn hash tuyến tính");
    }

    /// HỒI QUY cho phát hiện #1: các zone tại cùng tick phải trải rộng, không đồng pha.
    ///
    /// Công thức cũ `(31*(w+t) + z) mod 10^4 / 10^4` khiến zone z và z+1 lệch nhau
    /// ĐÚNG 0.0001, nên 64 zone chỉ trải trên 0.0063 — gần như đồng bộ hoàn toàn.
    ///
    /// Đo bằng hai đại lượng tổng hợp (spread và chênh lệch trung bình giữa zone kề)
    /// chứ KHÔNG dùng khoảng cách nhỏ nhất giữa mọi cặp: với 8 mẫu đều, xác suất tồn
    /// tại một cặp cách nhau < 0.01 là ~44% ngay cả với RNG hoàn hảo — đó là test
    /// mong manh, không phải test.
    ///
    /// Ngưỡng đã kiểm chứng số trên 3600 cặp (seed, tick):
    /// RNG mới cho spread tệ nhất 0.825 và chênh lệch kề tệ nhất 0.198;
    /// hash cũ cho 0.0063 và 0.0001. Biên phân biệt ~100x và ~2000x.
    #[test]
    fn test_zones_are_spread_out_at_same_tick() {
        const ZONES: u64 = 64;
        let vals: Vec<f64> = (0..ZONES).map(|z| rng_unit(1, 100, z, 1)).collect();

        let max = vals.iter().cloned().fold(f64::MIN, f64::max);
        let min = vals.iter().cloned().fold(f64::MAX, f64::min);
        let spread = max - min;
        assert!(
            spread > 0.5,
            "64 zone chỉ trải trên {} — hash cũ cho 0.0063, tức vẫn đồng pha",
            spread
        );

        let mean_adjacent: f64 = vals
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .sum::<f64>()
            / (ZONES - 1) as f64;
        assert!(
            mean_adjacent > 0.10,
            "chênh lệch trung bình giữa hai zone kề là {} — hash cũ cho đúng 0.0001",
            mean_adjacent
        );
    }

    /// Các stream khác nhau phải không tương quan.
    #[test]
    fn test_streams_are_independent() {
        for t in 0..100u64 {
            let a = rng_unit(1, t, 0, STREAM_CULTURAL_INNOVATION);
            let b = rng_unit(1, t, 0, STREAM_CULTURAL_MYTH);
            assert!((a - b).abs() > 1e-6, "tick {}: hai stream trùng giá trị", t);
        }
    }

    #[test]
    fn test_rng_signed_in_range() {
        for t in 0..10_000u64 {
            let s = rng_signed(1, t, 0, 1);
            assert!((-1.0..1.0).contains(&s), "tick {}: s = {}", t, s);
        }
    }

    /// Bernoulli với p = 0.01 trên 100k mẫu phải cho ~1000 lần, sai số < 15%.
    #[test]
    fn test_rng_bernoulli_frequency() {
        let hits = (0..100_000u64)
            .filter(|&t| rng_bernoulli(1, t, 0, 1, 0.01))
            .count();
        assert!(
            (850..=1150).contains(&hits),
            "p=0.01 trên 100k cho {} lần, ngoài dải [850, 1150]",
            hits
        );
    }

    /// HỒI QUY cho phát hiện #3: khoảng cách giữa các biến cố hiếm phải BIẾN THIÊN.
    /// Công thức cũ cho khoảng cách hằng 10304.
    #[test]
    fn test_rare_event_gaps_vary() {
        let hits: Vec<u64> = (0..200_000u64)
            .filter(|&t| rng_bernoulli(1, t, 0, STREAM_BLACK_SWAN, 1.0 / 10_000.0))
            .collect();
        assert!(hits.len() >= 5, "quá ít biến cố để kiểm tra: {}", hits.len());
        let gaps: Vec<u64> = hits.windows(2).map(|w| w[1] - w[0]).collect();
        let first = gaps[0];
        assert!(
            gaps.iter().any(|&g| g != first),
            "mọi khoảng cách đều bằng {} — vẫn là máy đếm nhịp",
            first
        );
    }

    /// Cổng sinh cổ vật và khối lượng cổ vật phải là hai lần rút độc lập.
    /// Bản đầu dùng CHUNG toạ độ (STREAM_ARTIFACT cho cả cổng lẫn khối lượng), nên hễ
    /// cổng mở (rng_unit < 0.01) thì cùng giá trị đó lại được đọc làm mass_u < 0.01 —
    /// khối lượng luôn kẹt trong [1.0, 1.04) thay vì trải đều [1.0, 5.0).
    #[test]
    fn test_artifact_mass_is_independent_of_its_gate() {
        let mut masses = Vec::new();
        for tick in 0..200_000u64 {
            if rng_bernoulli(1, tick, 0, STREAM_ARTIFACT, 0.01) {
                masses.push(1.0 + rng_unit(1, tick, 0, STREAM_ARTIFACT_MASS) * 4.0);
            }
        }
        // p=0.01 trên 200k tick kỳ vọng ~2000 lần mở cổng (độ lệch chuẩn ~44.5);
        // 500 là biên an toàn rất xa dưới kỳ vọng, chỉ để bắt lỗi cấu hình thô.
        assert!(masses.len() > 500, "quá ít mẫu để kết luận: {}", masses.len());
        let max = masses.iter().cloned().fold(f64::MIN, f64::max);
        let mean = masses.iter().sum::<f64>() / masses.len() as f64;
        // Với ~2000 mẫu độc lập đều trên [1,5), max kỳ vọng cực gần 5.0 (còn dưới
        // lỗi cũ, max bị chặn < 1.04). 4.5 là ngưỡng phân biệt rõ ràng hai kịch bản.
        assert!(max > 4.5, "khối lượng lớn nhất chỉ {} — vẫn tương quan với cổng", max);
        assert!(
            (mean - 3.0).abs() < 0.2,
            "trung bình {} lệch khỏi 3.0 kỳ vọng của phân bố đều [1,5)",
            mean
        );
    }
}
