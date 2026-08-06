//! Golden master: chốt quỹ đạo mô phỏng cho một seed cố định.
//!
//! Khi test này đỏ, nghĩa là động lực học đã thay đổi. Đó không nhất thiết là lỗi —
//! nhưng BẮT BUỘC phải cập nhật hằng số dưới đây trong cùng commit gây ra thay đổi,
//! kèm một dòng giải thích vì sao. Golden master đổi mà không giải thích = reject.

use worldos_core::cascade::tick_with_cascade;
use worldos_core::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

/// FNV-1a 64-bit trên biểu diễn JSON của state — ổn định giữa các lần chạy
/// vì serde_json giữ nguyên thứ tự field của struct.
fn hash_state(state: &UniverseState) -> u64 {
    let json = serde_json::to_string(state).expect("state phải serialize được");
    json.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn build_world() -> WorldConfig {
    WorldConfig {
        world_id: 1,
        world_seed: Some(serde_json::json!(20260804u64)),
        origin: "golden".to_string(),
        ..Default::default()
    }
}

fn build_state() -> UniverseState {
    let mut s = UniverseState::new(1);
    for i in 0..5u32 {
        let mut z = ZoneState::new(100.0);
        z.entropy = 0.2 + i as f64 * 0.05;
        z.structured_mass = 40.0;
        z.population_proxy = 0.4;
        z.knowledge_frontier = 0.1;
        z.update_material_stress();
        s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
    }
    // Vòng 5 đỉnh — mọi zone có đúng 2 láng giềng.
    for i in 0..5usize {
        s.zones[i].neighbors = vec![((i + 4) % 5) as u32, ((i + 1) % 5) as u32];
    }
    s
}

/// Chạy hai lần trong cùng tiến trình phải cho hash giống hệt.
#[test]
fn test_golden_master_is_self_consistent() {
    let run = || {
        let world = build_world();
        let mut state = build_state();
        for _ in 0..1000 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }
        hash_state(&state)
    };
    assert_eq!(run(), run(), "hai lần chạy cùng seed cho hash khác nhau");
}

/// Hash chốt. Cập nhật khi (và chỉ khi) động lực học thay đổi có chủ đích.
#[test]
fn test_golden_master_hash_is_pinned() {
    let world = build_world();
    let mut state = build_state();
    for _ in 0..1000 {
        let idx = state.build_macro_index();
        tick_with_cascade(&mut state, &world, 4, Some(&idx));
    }

    // NOTE: chạy `cargo test golden_master -- --nocapture` để lấy giá trị hiện tại.
    //
    // Re-baseline P3 Task 1: bỏ decay FIELD_PRESERVATION_RATE áp lên Φ trong pha 𝒟.
    // Φ là đại lượng phái sinh (ℒ tính lại mỗi tick), nên nhân thêm 0.4 chỉ làm mọi
    // giá trị civ_fields xuất ra thấp hơn công thức ~60% mà không mang nghĩa gì.
    // Quỹ đạo đổi là hệ quả có chủ đích: civ_fields giờ cao hơn ~2.5 lần.
    //
    // Re-baseline P1 Task 1: `diffusion_rate` và `entropy_coefficient` giờ biến thiên
    // theo từng zone trong dải [0.5x, 1.5x] giá trị genome, dẫn tất định từ
    // (world_seed, zone_id). Trước đây một genome duy nhất áp cho cả vũ trụ nên mọi
    // zone có cùng động lực học vi mô và khuếch tán kéo tất cả về một giá trị chung.
    // 5 zone của fixture giờ mỗi zone một β và k1 riêng → quỹ đạo đổi.
    // Ổn định số vẫn giữ: β_max = 0.05 × 1.5 = 0.075, ψ_max = 2.5 (CascadePhase::Collapse)
    // → βψ_max = 0.1875 < 1, trong biên ổn định của lược đồ Euler.
    //
    // Re-baseline P1 Task 2: PotentialFieldEngine nhận số hạng nguồn. Trước đây chỉ có
    // decay 0.97 + khuếch tán bảo toàn tổng, nên Σ P_i → 0 theo 0.97^t và cả 5 trường
    // áp lực bằng 0 vĩnh viễn sau ~230 tick. Giờ chúng hội tụ về trạng thái ổn định
    // phụ thuộc trạng thái zone thay vì về 0.
    //
    // Re-baseline P1 Task 3: trường cảm xúc nhận xung từ trạng thái zone, và decay của
    // EmotionFieldEngine chuyển từ phép TRỪ sang phép NHÂN. Phép trừ không cho điểm
    // cân bằng trong nào (impulse < decay → về 0; impulse > decay → bão hoà 1), tức
    // trường chỉ mang hai giá trị. Xem emotion_field.rs.
    //
    // Re-baseline P1 Task 4: bỏ hai ngưỡng vực thẳm. Bùng nổ trí tuệ kích hoạt trơn
    // (sigmoid quanh 0.6) thay vì `if score > 0.6`, nên zone dưới ngưỡng cũ giờ nhận
    // boost nhỏ. Hazard bỏ điều kiện cứng `p >= COLLAPSE_THRESHOLD` — trước đây nó
    // cộng thêm vào sigmoid làm P_eff ∈ [0.5, 1], tức sigmoid không làm mềm gì cả.
    //
    // Re-baseline: sổ scar có vòng đời (scar_ledger.rs). Trước đây `state.scars` là mảng
    // chỉ-append — đo được 149.442 mục và 29,5 MB JSON ở tick 2000, tăng tuyến tính vô
    // hạn, và cái state đó được ghi vào universes.state_vector cùng MỌI hàng
    // universe_snapshots. Giờ scar có cường độ, tiêu tán dần, scar mạnh nhất được khải lộ
    // thành huyền thoại khi sổ đầy, và có trần cứng. Cùng kịch bản đó: 256 mục / 104 KB.
    // StructuredScar cũng có thêm trường `intensity` nên biểu diễn JSON đổi.
    //
    // Re-baseline: khải lộ hấp thụ đám scar còn lại, myth_belief phai dần, và can thiệp
    // thần thánh tiêu thụ chính phẩm chất nó dùng. Ba thứ cùng biến trạng thái đóng băng
    // thành chu trình: sổ scar lên xuống 41–59 thay vì dính trần 256, và myth_belief dao
    // động 0.90–1.00 với phương sai giữa các zone 0.013–0.026 thay vì ghim 1.0 từ tick 500.
    // Re-baseline P2 Task 5: entropy có sink vô điều kiện. Trước đây nguồn duy nhất chạy
    // mọi tick là +0.003 còn mọi sink đều có điều kiện, cộng thêm một sàn cứng
    // `.max(DRIFT)` ở local_update.rs:61 — zone không có Ruler ghim ở trần 1.0 từ ~tick
    // 330. Giờ mỗi tick chạy `H' = clamp(H + drift − λ·H, 0, 1)` với
    // `λ = λ_base·(1 + κ·clamp(structured/base, 0, 1))`, sàn cứng đã xoá, và mặc định
    // genome đổi từ (λ_base, κ) = (0.0, 0.0) sang (0.013, 6.0) — tâm cửa sổ nội đo được
    // ở Task 4 (docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md). Sink bật
    // theo mặc định chính là lý do hash đổi.
    //
    // Re-baseline P2 Task 9: `KernelGenome::default()` đổi từ genome tay sang genome
    // thắng cuộc của search 10 chiều (`bin/calibrate`, 200 trial × 3 seed × 2000 tick,
    // J = 1.463870 so với baseline J = 1.033624, +41.6%). Cả 10 chiều đổi cùng lúc — xem
    // docs/superpowers/specs/2026-08-06-genome-calibration-results.md để biết bảng đầy đủ.
    //
    // Re-baseline P2 Task 9b: hiệu chuẩn LẠI sau khi sửa hai khiếm khuyết của vòng Task 9.
    // (1) `objective()` đặt `target_event_density = 20.0` trong khi dải `event_density` khả
    // dĩ đo được trên 2000 genome là [31, 3881] — 0/2000 trial rơi xuống dưới 20, nên "phạt
    // hai đầu" thực chất đơn điệu giảm trên toàn miền và, vì là số hạng lớn nhất của J
    // (biên độ 4.80 so với 1.24/0.87 của hai số hạng kia), nó át phần còn lại. Target giờ
    // là 313.0 — trung bình nhân của phân bố đo được. (2) `bin/calibrate` lấy mẫu
    // `scar_decay_per_tick` từ 0.98, dưới bất biến trí nhớ mà
    // `scar_ledger::tests::test_strong_scars_outlive_weak_ones` đã khẳng định (cần
    // `d^299 > 0.1`, tức `d > 0.99233`); cận dưới giờ là 0.9930.
    // `KernelGenome::default()` đổi cả 10 chiều sang genome hạng 1/1000 trial dưới hàm mục
    // tiêu đã sửa. Mặc định genome thay đổi ⇒ fixture này (không mang genome tường minh,
    // nên rơi về `unwrap_or_default()` ở local_update/diffusion/cascade) đổi động lực học
    // từ tick 0.
    //
    // Re-baseline P2 Task 9b FIX ROUND 1 — lần thứ hai và cuối cùng trong task này. Hai
    // nguyên nhân, cả hai bắt buộc:
    // (1) Cửa sổ khả thi của `scar_decay_per_tick`/`myth_decay_per_tick` được suy lại từ
    //     MỌI assertion của các test bất biến sổ scar, không phải chỉ vế đầu tiên cắn mình.
    //     Round 0 chỉ suy `d > 0.1^(1/299) = 0.992329` (vế `intensity > 0.1`) và bỏ lọt
    //     `d < 0.4^(1/299) = 0.996940` (vế `scars.len() == 1`), nên cận trên 0.9995 để
    //     39,4% dải lấy mẫu vi phạm — TỆ HƠN 13,1% của cận cũ. Cận giờ là
    //     `scar_ledger::{SCAR_DECAY_MIN, SCAR_DECAY_MAX, MYTH_DECAY_MAX}`.
    // (2) `target_event_density` 313.0 → 361.0: lập luận chịu lực là đỉnh của tổng ba số
    //     hạng không-density của J (3.5093 tại ed_geo = 361.2), không phải trung bình nhân.
    //     Đo độ nhạy: search ở 313/361/474 cho CÙNG genome thắng, nên đổi này không đổi kết
    //     quả — nhưng lý lẽ được ghi phải là lý lẽ thật sự chịu lực.
    // Genome thắng vẫn là CÙNG một trial như round 0; chỉ hai chiều có cận đổi thì đổi giá
    // trị (myth 0.9959050654845132 → 0.9954972432926025, scar 0.9930560938647486 →
    // 0.99283193035378). Tám chiều còn lại giống hệt. J = 3.856349 so với 0.700462 của
    // genome Task 9 chấm bằng CÙNG hàm mục tiêu cuối.
    const EXPECTED_HASH: u64 = 3536483372854442860;

    let actual = hash_state(&state);
    assert_eq!(
        actual, EXPECTED_HASH,
        "\nGolden master đã đổi.\n  hash mới = {}\n\
         Nếu đây là thay đổi có chủ đích, cập nhật EXPECTED_HASH và ghi lý do vào commit.",
        actual
    );
}

/// Seed khác phải cho hash khác — xác nhận seed thực sự được dùng.
#[test]
fn test_different_seed_gives_different_hash() {
    let run = |seed: u64| {
        let world = WorldConfig {
            world_seed: Some(serde_json::json!(seed)),
            ..build_world()
        };
        let mut state = build_state();
        for _ in 0..1000 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }
        hash_state(&state)
    };
    assert_ne!(run(1), run(2), "hai seed cho cùng hash — seed không có tác dụng");
}
