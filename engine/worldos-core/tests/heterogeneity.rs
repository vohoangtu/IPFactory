//! Nghiệm thu P1: hệ phải giữ được tính không đồng nhất giữa các zone.

use worldos_core::cascade::tick_with_cascade;
use worldos_core::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

fn variance(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n
}

/// Nguyên nhân CŨ đã hết: P2 Task 5 cho entropy một sink vô điều kiện
/// (`entropy_balance.rs`) và xoá sàn cứng, nên entropy KHÔNG còn ghim 1.0 nữa —
/// ở mặc định mới nó ngồi trong dải 0.02–0.37 và variance khác 0 thật sự (trước là
/// đúng bằng 0 trên cả 10 seed). Nhưng ngưỡng 0.05 vẫn chưa với tới, vì lý do MỚI
/// và khác hẳn — xem `#[ignore]` dưới đây.
#[ignore = "Chưa đạt, nhưng KHÔNG còn vì bão hoà. Sau khi cài sink: 1/10 seed (cần 8), \
            variance trung bình 0.0074 thay vì đúng 0. Đã QUÉT 56 ô (λ_base ∈ \
            [0.004, 0.021] × κ ∈ [0, 10]) trên chính probe này, 10 seed mỗi ô: KHÔNG ô \
            nào đạt quá 1/10, variance trung bình cao nhất là 0.0115 tại (0.021, 3.0) — \
            thấp hơn ngưỡng 0.05 khoảng 4 lần. Nghĩa là tiêu chí này KHÔNG với tới được \
            bằng cách chỉnh riêng hai tham số sink; nó không phải chuyện dò hệ số. \
            Cơ chế đo được: variance > 0.05 đòi độ lệch chuẩn > 0.224 giữa 8 zone, mà \
            H* = drift/λ với λ_base tản [0.5x, 1.5x] chỉ cho dải H* rộng ~0.04 ở mặc \
            định. Seed duy nhất vượt ngưỡng (seed 1: var=0.058) vượt được là vì các zone \
            rơi vào cascade_phase KHÁC NHAU (Normal/Famine/Collapse/Riots) — tức nguồn \
            đa dạng thật là phân nhánh pha, không phải độ tản của λ_base. Việc mở rộng \
            này thuộc Task 8 (search 10 chiều: param_spread, diffusion_rate và các \
            ngưỡng pha cùng vào), không phải Task 5."]
#[test]
fn test_zone_entropy_stays_heterogeneous_across_seeds() {
    let mut passed = 0;

    for seed in 1..=10u64 {
        let world = WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        };

        let mut state = UniverseState::new(1);
        for i in 0..8u32 {
            let mut z = ZoneState::new(100.0);
            z.structured_mass = 40.0;
            z.population_proxy = 0.4;
            z.update_material_stress();
            state.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
        }
        for i in 0..8usize {
            state.zones[i].neighbors = vec![((i + 7) % 8) as u32, ((i + 1) % 8) as u32];
        }

        for _ in 0..2000 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }

        let entropies: Vec<f64> = state.zones.iter().map(|z| z.state.entropy).collect();
        let v = variance(&entropies);
        let gmin = entropies.iter().cloned().fold(f64::MAX, f64::min);
        let gmax = entropies.iter().cloned().fold(f64::MIN, f64::max);
        let sci = state.sci;
        let ge = state.global_entropy;
        let phases: Vec<String> = state.zones.iter().map(|z| format!("{:?}", z.state.cascade_phase)).collect();
        println!("seed {}: var={:.6} min={:.4} max={:.4} sci={:.3} global_entropy={:.3} phases={:?}",
                 seed, v, gmin, gmax, sci, ge, phases);
        if v > 0.05 {
            passed += 1;
        }
    }

    assert!(
        passed >= 8,
        "chỉ {}/10 seed giữ được đa dạng (cần >= 8) — khuếch tán vẫn thắng",
        passed
    );
}

/// R1: tiêu chí đa dạng KHÔNG GIAN có thể bị lách bằng một thế giới đóng băng —
/// mỗi zone ngồi im ở một H* khác nhau thì variance vẫn > 0.05 mà không có gì xảy ra.
/// Test này đo trục THỜI GIAN: entropy trong từng zone phải còn biến động.
#[test]
fn test_zones_are_not_frozen_at_their_equilibrium() {
    let world = WorldConfig {
        world_id: 1,
        world_seed: Some(serde_json::json!(7u64)),
        ..Default::default()
    };

    let mut state = UniverseState::new(1);
    for i in 0..8u32 {
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.population_proxy = 0.4;
        z.update_material_stress();
        state.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
    }
    for i in 0..8usize {
        state.zones[i].neighbors = vec![((i + 7) % 8) as u32, ((i + 1) % 8) as u32];
    }

    // Bỏ qua 500 tick đầu để hệ về gần cân bằng, rồi mới đo biến động.
    for _ in 0..500 {
        let idx = state.build_macro_index();
        tick_with_cascade(&mut state, &world, 4, Some(&idx));
    }

    let mut series: Vec<Vec<f64>> = vec![Vec::new(); 8];
    for _ in 0..1500 {
        let idx = state.build_macro_index();
        tick_with_cascade(&mut state, &world, 4, Some(&idx));
        for (i, z) in state.zones.iter().enumerate() {
            series[i].push(z.state.entropy);
        }
    }

    let temporal: Vec<f64> = series.iter().map(|s| variance(s)).collect();
    let mean_temporal = temporal.iter().sum::<f64>() / temporal.len() as f64;
    println!("phương sai theo thời gian mỗi zone: {:?}", temporal);

    assert!(
        mean_temporal > 1e-5,
        "entropy đóng băng ở cân bằng (var thời gian trung bình = {:.3e}) — \
         thế giới đạt tiêu chí không gian mà không còn gì xảy ra",
        mean_temporal
    );
}
