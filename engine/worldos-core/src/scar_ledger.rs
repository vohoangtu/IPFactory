//! Sổ scar: sinh, tiêu tán, và khải lộ thành huyền thoại.
//!
//! Trước đây `state.scars` là một mảng chỉ có append, không cắt tỉa, không cường độ.
//! Đo thật ở tick 2000: **149.442 scar, state JSON 29,5 MB**, tăng tuyến tính vô hạn —
//! và cái state đó được serialize vào `universes.state_vector` cùng MỌI hàng
//! `universe_snapshots`. Phình vô hạn là sai thiết kế, không phải chuyện tối ưu.
//!
//! Vòng đời đúng:
//!   1. **Tiêu tán** — mỗi scar mất cường độ mỗi tick; dưới sàn thì biến mất. Chuyện
//!      nhỏ bị lãng quên, chuyện lớn hằn lâu.
//!   2. **Khải lộ** — khi sổ đầy tới ngưỡng, scar MẠNH NHẤT được đem ra khải lộ. Rút
//!      xác suất tất định theo chính cường độ của nó: thành công thì nó rời sổ và hoá
//!      thành huyền thoại (nâng `myth_belief` của zone, chảy tiếp vào `civ_fields.meaning`
//!      và áp lực tôn giáo); thất bại thì nó ở lại nhưng yếu hẳn đi, rồi tiêu tán dần.
//!   3. **Trần cứng** — nếu nguồn phát dội quá nhanh, giữ lại đúng những scar mạnh nhất.
//!      Đây là lưới an toàn để dung lượng state bị chặn bất kể động lực học.

use crate::rng::{rng_unit, STREAM_SCAR_REVELATION};
use crate::types::{Fix, KernelGenome, UniverseState};

/// Hệ số tiêu tán mỗi tick. 0.995 → scar cường độ 1.0 sống ~780 tick, 0.05 sống ~183 tick.
///
/// Từ P2 giá trị chạy thực tế là `genome.scar_decay_per_tick`; hằng này là **nguồn duy
/// nhất** của mặc định đó — `types.rs::default_scar_decay()` trả về CHÍNH nó. Đổi hằng
/// này là đổi mặc định genome, và
/// `genome_tests::test_new_dimensions_default_to_the_constants_they_replace` sẽ đỏ.
/// Ràng buộc đó là có chủ đích: trước fix round 1 hàm default trả về literal `0.995`
/// riêng, nên test kia so literal với literal và không thể đỏ.
pub const SCAR_DECAY_PER_TICK: Fix = 0.995;

/// Dưới ngưỡng này thì scar bị quên hẳn.
pub const SCAR_MIN_INTENSITY: Fix = 0.02;

// ---------------------------------------------------------------------------------------
// Cửa sổ khả thi của hai hệ số tiêu tán, SUY RA TỪ CHÍNH CÁC TEST BẤT BIẾN Ở DƯỚI.
//
// Đặt ở đây chứ không ở `bin/calibrate.rs`: đây là bất biến của ENGINE (module này định
// nghĩa vòng đời scar/myth), không phải tham số của vòng search. `bin/calibrate.rs` tham
// chiếu vào đây; test guard bên đó dựng lại ĐIỀU KIỆN một cách độc lập chứ không đọc hằng,
// để hạ hằng xuống là test đỏ.
//
// Bài học Task 9b fix round 1: vòng trước chỉ suy ra MỘT vế của `test_strong_scars_
// outlive_weak_ones` (vế `intensity > 0.1`) rồi đặt cận dưới theo nó — và vô tình làm vế
// kia (`scars.len() == 1`) TỆ ĐI, vì cận trên 0.9995 nằm ngoài cửa sổ. Cửa sổ phải suy ra
// từ MỌI assertion mà bất biến khẳng định, không phải từ assertion đầu tiên cắn mình.
// ---------------------------------------------------------------------------------------

/// Cận DƯỚI của `scar_decay_per_tick`, từ vế `intensity > 0.1` của
/// `tests::test_strong_scars_outlive_weak_ones`.
///
/// Test chạy 299 lượt tiêu tán thuần (vòng `1..300`, sổ chỉ có 2 scar nên không lượt khải
/// lộ nào chen vào — xem `REVELATION_THRESHOLD = 64`) trên một scar cường độ 1.0, và đòi
/// nó còn > 0.1. Điều kiện: `d^299 > 0.1` ⇔ `d > 0.1^(1/299) = 0.992328623`.
///
/// `0.9928` = ngưỡng đó cộng biên; ở đó scar 1.0 còn **0.115250** so với ngưỡng 0.1,
/// tức dư **15,2%**. ĐO ĐƯỢC, không suy: quét lưới bước 0.0005 thấy 0.99200 hỏng
/// (intensity 0.090571) và 0.99250 đạt (0.105299) — ngưỡng giải tích nằm đúng giữa.
pub const SCAR_DECAY_MIN: Fix = 0.9928;

/// Cận TRÊN của `scar_decay_per_tick`, từ vế `scars.len() == 1` của cùng test đó.
///
/// Scar YẾU (cường độ 0.05) phải tiêu tán hết — tức tụt xuống dưới `SCAR_MIN_INTENSITY`
/// trong 299 lượt — nếu không sổ còn 2 mục và `assert_eq!(len, 1)` đỏ. Điều kiện:
/// `0.05·d^299 < 0.02` ⇔ `d^299 < 0.4` ⇔ `d < 0.4^(1/299) = 0.996940173`.
///
/// `0.9965` = ngưỡng đó trừ biên; ở đó scar yếu còn **0.017527** so với ngưỡng cắt 0.02,
/// tức thấp hơn **12,4%**. ĐO ĐƯỢC: 0.99650 đạt (n = 1), 0.99700 hỏng (n = 2).
///
/// Đây chính là vế mà fix round 0 bỏ sót: cận trên cũ 0.9995 để **39,4%** dải lấy mẫu vi
/// phạm vế này — TỆ HƠN 13,1% của cận cũ (0.98, 0.9995) mà nó thay thế.
pub const SCAR_DECAY_MAX: Fix = 0.9965;

/// Cận TRÊN của `myth_decay_per_tick`, từ `tests::test_myth_belief_fades_without_new_revelations`.
///
/// Test đặt `myth_belief = 1.0`, chạy 999 tick KHÔNG có scar nào (nên không khải lộ nào
/// nuôi lại), và đòi kết quả < 0.5. Điều kiện: `d^999 < 0.5` ⇔
/// `d < 0.5^(1/999) = 0.999306400`.
///
/// `0.9990` = ngưỡng đó trừ biên; ở đó myth còn **0.368063** so với ngưỡng 0.5, tức thấp
/// hơn **26,4%**. ĐO ĐƯỢC: 0.99900 đạt (0.368063), 0.99950 hỏng (0.606758).
///
/// Không có cận DƯỚI: quét toàn dải `[0.98, 0.9995]` thấy
/// `test_repeated_revelations_sustain_myth` (vế `m > 0.2`) đạt ở mọi điểm — khải lộ liên
/// tục bơm myth lên đủ nhanh để bù mọi tốc độ phai trong dải đó. Quét chéo 9×9 trên hộp
/// `scar ∈ [0.9925, 0.9973] × myth ∈ [0.980, 0.9992]` xác nhận test ghép đôi ấy KHÔNG
/// thêm ràng buộc nào ngoài hai cận scar ở trên.
pub const MYTH_DECAY_MAX: Fix = 0.9990;

/// Số scar khiến sổ "đầy" và kích hoạt một lượt khải lộ.
pub const REVELATION_THRESHOLD: usize = 64;

/// Trần cứng của sổ. Chặn dung lượng state kể cả khi nguồn phát dội.
pub const MAX_SCARS: usize = 256;

/// Khải lộ thành công nâng myth_belief bao nhiêu, trên mỗi đơn vị cường độ.
const MYTH_GAIN_PER_INTENSITY: Fix = 0.15;

/// Khải lộ thất bại thì scar còn lại bao nhiêu phần cường độ.
const FAILED_REVELATION_RETENTION: Fix = 0.5;

/// Huyền thoại phai mỗi tick nếu không được khải lộ mới nuôi.
///
/// Cùng nguyên tắc với scar: chuyện không được kể lại thì trôi khỏi trí nhớ tập thể.
/// Không có số hạng này, `myth_belief` chỉ đi lên và ghim ở 1.0 từ tick ~500 (đo được),
/// vì sổ scar nằm thường trực trên ngưỡng khải lộ nên khải lộ nổ mỗi tick. Ghim trần
/// thì huyền thoại hết giá trị kể chuyện: mọi zone tin như nhau, tuyệt đối, mãi mãi.
///
/// Từ P2 giá trị chạy thực tế là `genome.myth_decay_per_tick`; hằng này là **nguồn duy
/// nhất** của mặc định đó — `types.rs::default_myth_decay()` trả về CHÍNH nó. Cùng ràng
/// buộc như `SCAR_DECAY_PER_TICK` ở trên. Phải `pub` để `types.rs` gọi được; đó chính là
/// thứ làm nó hết dead code, nên không còn `#[allow(dead_code)]`.
pub const MYTH_DECAY_PER_TICK: Fix = 0.995;

/// Khải lộ thành công HẤP THỤ đám scar còn lại vào chính câu chuyện đó.
///
/// Chính sự tích luỹ mới làm nên huyền thoại — những vết hằn nhỏ là chất liệu của nó.
/// Khi câu chuyện được kể, chúng được kể cùng, nên cường độ còn lại này. Không có
/// bước hấp thụ thì sổ không bao giờ tụt xuống dưới ngưỡng: khải lộ nổ mỗi tick và
/// hoá ra chuyện thường ngày thay vì cột mốc.
const REVELATION_ABSORPTION: Fix = 0.4;

/// Chạy một lượt vòng đời sổ scar. Gọi đúng một lần mỗi tick.
///
/// Hai hệ số tiêu tán đến từ `genome` (P2), không còn là hằng biên dịch.
pub fn tick_scar_ledger(state: &mut UniverseState, world_seed: u64, genome: &KernelGenome) {
    // 0. Huyền thoại phai dần — cân bằng lại với đầu vào từ khải lộ.
    for z in &mut state.zones {
        z.state.cultural.myth_belief *= genome.myth_decay_per_tick;
    }

    // 1. Tiêu tán + quên chuyện nhỏ.
    for scar in &mut state.scars {
        scar.intensity *= genome.scar_decay_per_tick;
    }
    state.scars.retain(|s| s.intensity >= SCAR_MIN_INTENSITY);

    // 2. Sổ đầy → đem scar mạnh nhất ra khải lộ.
    if state.scars.len() >= REVELATION_THRESHOLD {
        if let Some(idx) = strongest_index(state) {
            let intensity = state.scars[idx].intensity;
            let zone_id = state.scars[idx].zone_id;

            // Cường độ CHÍNH LÀ xác suất khải lộ: scar mờ nhạt hiếm khi thành huyền thoại.
            let roll = rng_unit(world_seed, state.tick, idx as u64, STREAM_SCAR_REVELATION);
            if roll < intensity {
                if let Some(zid) = zone_id {
                    if let Some(z) = state.zones.iter_mut().find(|z| z.id == zid) {
                        z.state.cultural.myth_belief = (z.state.cultural.myth_belief
                            + intensity * MYTH_GAIN_PER_INTENSITY)
                            .clamp(0.0, 1.0);
                    }
                }
                state.scars.remove(idx);
                // Đám scar còn lại được kể cùng câu chuyện ấy, rồi lùi về nền.
                for other in &mut state.scars {
                    other.intensity *= REVELATION_ABSORPTION;
                }
                state.scars.retain(|s| s.intensity >= SCAR_MIN_INTENSITY);
            } else {
                state.scars[idx].intensity *= FAILED_REVELATION_RETENTION;
            }
        }
    }

    // 3. Trần cứng: giữ lại những scar mạnh nhất.
    if state.scars.len() > MAX_SCARS {
        state
            .scars
            .sort_by(|a, b| b.intensity.partial_cmp(&a.intensity).unwrap_or(std::cmp::Ordering::Equal));
        state.scars.truncate(MAX_SCARS);
    }
}

/// Chỉ số của scar mạnh nhất. Hoà thì lấy chỉ số nhỏ nhất — tất định.
fn strongest_index(state: &UniverseState) -> Option<usize> {
    state
        .scars
        .iter()
        .enumerate()
        .fold(None, |best: Option<(usize, Fix)>, (i, s)| match best {
            Some((_, bi)) if s.intensity <= bi => best,
            _ => Some((i, s.intensity)),
        })
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{KernelGenome, StructuredScar, UniverseState, ZoneState, ZoneStateSerial};

    fn scar(tick: u64, intensity: f64, zone: u32) -> StructuredScar {
        StructuredScar {
            tick,
            category: "test".to_string(),
            description: "s".to_string(),
            actor_id: None,
            zone_id: Some(zone),
            caused_by_id: None,
            metadata: serde_json::Value::Null,
            intensity,
        }
    }

    fn universe_with(scars: Vec<StructuredScar>) -> UniverseState {
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.cultural.myth_belief = 0.2;
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        s.scars = scars;
        s
    }

    /// Scar yếu phải tiêu tán hẳn theo thời gian.
    #[test]
    fn test_weak_scars_dissipate() {
        let mut s = universe_with(vec![scar(0, 0.02, 0)]);
        for t in 1..500u64 {
            s.tick = t;
            tick_scar_ledger(&mut s, 42, &KernelGenome::default());
        }
        assert!(s.scars.is_empty(), "scar yếu vẫn còn: {:?}", s.scars.len());
    }

    /// `KernelGenome::default()` phải nằm TRONG cả hai cửa sổ khả thi.
    ///
    /// Guard này tồn tại vì Task 9b đã suýt adopt một genome
    /// (`scar_decay_per_tick = 0.98017`) làm `test_strong_scars_outlive_weak_ones` đỏ, và
    /// thứ duy nhất bắt được là chạy nguyên bộ test — không có test nào NÓI RA ràng buộc.
    /// Nó cũng canh đúng thứ mà cận search KHÔNG canh được: bất kỳ đường nào đặt genome
    /// mặc định (adopt bằng tay, mutate, import) chứ không chỉ đường lấy mẫu của
    /// `bin/calibrate`.
    ///
    /// Điều kiện dựng lại ĐỘC LẬP từ phát biểu của các test kia, không đọc `SCAR_DECAY_MIN`
    /// / `SCAR_DECAY_MAX` / `MYTH_DECAY_MAX` — nếu ba hằng đó bị nới ra ngoài cửa sổ thật
    /// thì test này vẫn đỏ.
    #[test]
    fn test_default_genome_lies_inside_the_decay_invariant_windows() {
        let g = KernelGenome::default();

        // test_strong_scars_outlive_weak_ones, vế `intensity > 0.1`.
        let strong_left = g.scar_decay_per_tick.powi(299);
        assert!(
            strong_left > 0.1,
            "scar_decay {} để scar 1.0 chỉ còn {} ở tick 299 (cần > 0.1)",
            g.scar_decay_per_tick,
            strong_left
        );

        // test_strong_scars_outlive_weak_ones, vế `scars.len() == 1`: scar yếu 0.05 phải
        // bị `SCAR_MIN_INTENSITY` cắt trong cùng 299 lượt.
        let weak_left = 0.05 * g.scar_decay_per_tick.powi(299);
        assert!(
            weak_left < SCAR_MIN_INTENSITY,
            "scar_decay {} để scar yếu 0.05 còn {} ở tick 299 (cần < {}) — sổ còn 2 mục",
            g.scar_decay_per_tick,
            weak_left,
            SCAR_MIN_INTENSITY
        );

        // test_myth_belief_fades_without_new_revelations.
        let myth_left = g.myth_decay_per_tick.powi(999);
        assert!(
            myth_left < 0.5,
            "myth_decay {} để myth 1.0 còn {} ở tick 999 (cần < 0.5)",
            g.myth_decay_per_tick,
            myth_left
        );
    }

    /// Scar mạnh phải sống lâu hơn scar yếu.
    #[test]
    fn test_strong_scars_outlive_weak_ones() {
        let mut s = universe_with(vec![scar(0, 0.05, 0), scar(0, 1.0, 0)]);
        for t in 1..300u64 {
            s.tick = t;
            tick_scar_ledger(&mut s, 42, &KernelGenome::default());
        }
        assert_eq!(s.scars.len(), 1, "phải còn đúng scar mạnh");
        assert!(s.scars[0].intensity > 0.1);
    }

    /// Sổ scar phải BỊ CHẶN dù nguồn phát bao nhiêu đi nữa.
    /// Đây là hồi quy cho lỗi 149.442 scar / 29,5 MB state ở tick 2000.
    #[test]
    fn test_ledger_stays_bounded_under_flood() {
        let mut s = universe_with(vec![]);
        for t in 1..2000u64 {
            s.tick = t;
            for k in 0..75 {
                s.scars.push(scar(t, 0.5 + (k as f64) * 0.001, 0));
            }
            tick_scar_ledger(&mut s, 42, &KernelGenome::default());
        }
        assert!(
            s.scars.len() <= MAX_SCARS,
            "sổ phình tới {} mục (trần {})", s.scars.len(), MAX_SCARS
        );
    }

    /// Khi đủ ngưỡng, scar MẠNH NHẤT được khải lộ: rời sổ và nâng myth_belief của zone.
    #[test]
    fn test_strongest_scar_reveals_into_myth() {
        let mut scars: Vec<StructuredScar> = (0..REVELATION_THRESHOLD)
            .map(|i| scar(0, 0.30 + (i as f64) * 1e-4, 0))
            .collect();
        scars[REVELATION_THRESHOLD / 2].intensity = 1.0; // rõ ràng mạnh nhất
        let mut s = universe_with(scars);
        let myth_before = s.zones[0].state.cultural.myth_belief;

        s.tick = 1;
        tick_scar_ledger(&mut s, 42, &KernelGenome::default());

        let strongest_left = s.scars.iter().map(|c| c.intensity).fold(0.0, f64::max);
        assert!(strongest_left < 0.99, "scar mạnh nhất vẫn nằm nguyên trong sổ");
        assert!(
            s.zones[0].state.cultural.myth_belief > myth_before,
            "khải lộ thành công phải nâng myth_belief"
        );
    }

    /// Khải lộ thất bại: scar ở lại nhưng yếu đi, để rồi tiêu tán dần.
    #[test]
    fn test_failed_revelation_weakens_the_scar() {
        // seed chọn sao cho lượt rút thất bại — quét để tìm.
        let mut found = false;
        for seed in 1..200u64 {
            let mut scars: Vec<StructuredScar> = (0..REVELATION_THRESHOLD)
                .map(|_| scar(0, 0.1, 0))
                .collect();
            scars[0].intensity = 0.4;
            let mut s = universe_with(scars);
            s.tick = 1;
            tick_scar_ledger(&mut s, seed, &KernelGenome::default());
            let top = s.scars.iter().map(|c| c.intensity).fold(0.0, f64::max);
            if s.zones[0].state.cultural.myth_belief <= 0.2 && top > 0.0 && top < 0.4 {
                found = true;
                break;
            }
        }
        assert!(found, "không seed nào cho lượt khải lộ thất bại — cổng không phải xác suất");
    }

    /// Tất định: cùng seed cùng đầu vào cho cùng kết quả.
    #[test]
    fn test_ledger_is_deterministic() {
        let run = || {
            let mut s = universe_with((0..REVELATION_THRESHOLD).map(|i| scar(0, 0.2 + i as f64 * 1e-3, 0)).collect());
            s.tick = 1;
            tick_scar_ledger(&mut s, 7, &KernelGenome::default());
            (s.scars.len(), s.zones[0].state.cultural.myth_belief)
        };
        assert_eq!(run(), run());
    }

    /// Huyền thoại không được nuôi thì phải phai — cùng nguyên tắc với scar.
    ///
    /// Nếu không, `myth_belief` chỉ đi lên: sổ scar luôn nằm trên ngưỡng khải lộ (đo
    /// được: 256/256 mục từ tick ~500 vì cascade_event dội liên tục), nên khải lộ nổ
    /// MỖI TICK và myth ghim ở 1.0 từ tick 500. Ghim trần thì huyền thoại mất hết giá
    /// trị kể chuyện — mọi zone tin như nhau, tuyệt đối, mãi mãi.
    #[test]
    fn test_myth_belief_fades_without_new_revelations() {
        let mut s = universe_with(vec![]);
        s.zones[0].state.cultural.myth_belief = 1.0;
        for t in 1..1000u64 {
            s.tick = t;
            tick_scar_ledger(&mut s, 42, &KernelGenome::default());
        }
        let m = s.zones[0].state.cultural.myth_belief;
        assert!(m < 0.5, "myth_belief giữ nguyên ở {} dù không có khải lộ nào", m);
    }

    /// Nhưng khải lộ liên tục phải giữ được huyền thoại sống — cân bằng, không phải
    /// một chiều xuống.
    #[test]
    fn test_repeated_revelations_sustain_myth() {
        let mut s = universe_with(vec![]);
        for t in 1..500u64 {
            s.tick = t;
            for _ in 0..3 {
                s.scars.push(scar(t, 0.9, 0));
            }
            tick_scar_ledger(&mut s, 42, &KernelGenome::default());
        }
        let m = s.zones[0].state.cultural.myth_belief;
        assert!(m > 0.2, "khải lộ liên tục mà myth vẫn tụt về {}", m);
        assert!(m < 0.999, "myth vẫn ghim trần: {}", m);
    }
}
