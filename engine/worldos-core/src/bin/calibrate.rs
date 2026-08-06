//! Vòng hiệu chuẩn genome.
//!
//! Chạy:
//!   cargo run --release -p worldos-core --bin calibrate -- --trials 200 --ticks 2000 --seeds 3
//!
//! In JSON ra stdout: danh sách genome đã thử kèm điểm J, sắp xếp giảm dần.
//!
//! Random search chứ không phải CMA-ES: 10 chiều còn dưới ngưỡng ~15 nơi random search
//! xuống cấp, và nó song song hoàn hảo, không siêu tham số nào phải chỉnh.

use worldos_core::quality::{measure, objective, temporal_term, ObjectiveWeights, TrajectoryQuality};
use worldos_core::rng::rng_unit;
use worldos_core::types::{KernelGenome, UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

/// Stream riêng cho việc lấy mẫu genome — không đụng stream nào của mô phỏng.
const STREAM_SEARCH: u64 = 1_000;

/// Drift entropy, phải khớp `constants::ENTROPY_DRIFT_PER_TICK`.
const DRIFT: f64 = 0.003;

/// Cận trên/dưới của không gian tìm kiếm, theo thứ tự chiều.
///
/// `diffusion_rate` cận trên 0.25 xuất phát từ bất biến ổn định Euler
/// `beta * (1 + param_spread) * psi_max < 1` với `psi_max = 2.5`. Vì `param_spread` giờ
/// cũng là chiều search, cặp này bị ràng buộc GHÉP ĐÔI trong `sample_genome`, không phải
/// bằng cận độc lập.
const B_DIFFUSION: (f64, f64) = (0.005, 0.25);
const B_ENTROPY_COEF: (f64, f64) = (0.2, 3.0);
const B_MUTATION: (f64, f64) = (0.0, 0.30);
const B_GRAVITY: (f64, f64) = (0.0, 3.0);
const B_COMPLEXITY: (f64, f64) = (0.0, 3.0);

/// `entropy_sink_rate` (λ_base) / `entropy_order_coupling` (κ) — cận lấy TỪ BẢNG ĐO ở
/// Task 4 (`docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md`), không đoán.
///
/// Cửa sổ nội đo được KHÔNG phải hình chữ nhật — nó là một cái nêm: λ_base thấp cần κ đủ
/// lớn để thoát trần (dính trần ở λ_base=0.003 khi κ<8), và κ khả dụng CO LẠI khi λ_base
/// tăng (ở λ_base=0.013, nội chỉ tới κ=10; ở λ_base=0.031, nội chỉ tới κ=4). Trung điểm
/// ngây thơ của hai trục, `(0.017, 10)`, đo được RƠI VÀO Ô DÍNH SÀN — bằng chứng cụ thể là
/// coi cửa sổ như hình chữ nhật chọn phải điểm tệ.
///
/// Cách xử lý ở đây: lấy `entropy_sink_rate` đều trên toàn dải tồn tại-nội trừ đoạn
/// [0.003, 0.005) sát trần (đoạn đó cần κ khởi điểm > 0, phá vỡ giả định "κ luôn bắt đầu
/// từ 0" — xem `kappa_max_at` và task-8-report.md phần "đánh đổi"), rồi lấy
/// `entropy_order_coupling` đều trên `[0, kappa_max_at(entropy_sink_rate)]` — cận trên PHỤ
/// THUỘC λ_base vừa rút, nội suy tuyến tính TRỰC TIẾP từ các ô TRUE lớn nhất đo được trong
/// bảng lưới, nhân biên an toàn 0.8 để chống sai số nội suy giữa hai điểm lưới liền kề
/// (lưới đo thô: bước 0.002 theo λ_base, bước 2.0 theo κ). Đây LÀ lấy mẫu hình nêm thật —
/// không phải lấy mẫu hình hộp rồi kẹp: kẹp sẽ dồn khối xác suất lên đúng cận trên
/// `kappa_max_at(λ_base)` (một khối lượng điểm/atom tại biên), còn rút đều trực tiếp trên
/// `[0, kappa_max_at(λ_base)]` cho phân bố liên tục, không có atom nào.
const B_SINK: (f64, f64) = (0.005, 0.031);
const B_COUPLING: (f64, f64) = (0.0, 20.0);

const B_SPREAD: (f64, f64) = (0.0, 1.0);
/// Hai dải tiêu tán KHÔNG có cận tự do — chúng là CỬA SỔ KHẢ THI của các bất biến engine,
/// định nghĩa ở `scar_ledger.rs` ngay cạnh những test suy ra chúng. Xem
/// `scar_ledger::{SCAR_DECAY_MIN, SCAR_DECAY_MAX, MYTH_DECAY_MAX}` để biết đạo hàm đầy đủ
/// của TỪNG ĐẦU, kèm số đo lưới xác nhận.
///
/// Search không được đề cử điểm ngoài miền khả thi — cùng nguyên tắc với bất biến ổn định
/// Euler và hình nêm λ/κ ở trên. Task 8 bỏ sót cả hai bất biến này; Task 9b fix round 0 vá
/// được ĐÚNG MỘT VẾ của một trong hai (cận dưới của scar) và vô tình làm vế còn lại tệ đi
/// — cận trên 0.9995 để 39,4% dải vi phạm `scars.len() == 1`, so với 13,1% của cận cũ.
/// Fix round 1 suy ra cả bốn đầu từ chính các assertion.
const B_MYTH_DECAY: (f64, f64) = (0.98, worldos_core::scar_ledger::MYTH_DECAY_MAX);
const B_SCAR_DECAY: (f64, f64) = (
    worldos_core::scar_ledger::SCAR_DECAY_MIN,
    worldos_core::scar_ledger::SCAR_DECAY_MAX,
);

const PSI_MAX: f64 = 2.5;

/// Bội số drift mà λ PER-ZONE nhỏ nhất phải vượt.
///
/// 1.34 là con số đã dùng ngầm ở `sample_genome` từ Task 8 (`DRIFT * 1.34 = 0.00402`, xấp
/// xỉ mép dưới đo được của cửa sổ nội trong bảng lưới Task 4). Khác biệt ở đây: nó được áp
/// cho λ NHỎ NHẤT MỘT ZONE CÓ THỂ NHẬN, không phải cho λ_base danh nghĩa.
const SINK_DRIFT_MARGIN: f64 = 1.34;

/// Biên an toàn nhân vào κ nội suy — chừa đệm cho sai số nội suy giữa hai điểm lưới đo
/// liền kề (bước lưới: 0.002 theo λ_base, 2.0 theo κ) và cho sai số của chính phép đo
/// (`is_interior` gần ngưỡng floor 0.02 ở vài ô biên).
const KAPPA_SAFETY_MARGIN: f64 = 0.8;

/// (λ_base, κ TRUE lớn nhất đo được tại λ_base đó) — chép TRỰC TIẾP từ bảng lưới đầy đủ
/// trong docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md (mục "Full grid
/// output"). Chỉ các hàng λ_base >= 0.005 được đưa vào — dưới mức đó (λ_base=0.001,
/// 0.003) κ=0 dính TRẦN chứ không dính sàn, tức cận dưới của κ không còn là 0 nữa; xử lý
/// đúng đoạn đó cần một κ SÀN phụ thuộc λ_base nữa, việc bị bỏ qua có chủ đích ở đây (xem
/// task-8-report.md).
const KAPPA_CEILING_PTS: [(f64, f64); 14] = [
    (0.005, 20.0),
    (0.007, 20.0),
    (0.009, 16.0),
    (0.011, 14.0),
    (0.013, 10.0),
    (0.015, 10.0),
    (0.017, 8.0),
    (0.019, 6.0),
    (0.021, 6.0),
    (0.023, 6.0),
    (0.025, 4.0),
    (0.027, 4.0),
    (0.029, 4.0),
    (0.031, 4.0),
];

/// Cận trên tất định của `entropy_order_coupling` tại một `entropy_sink_rate` cho trước —
/// nội suy tuyến tính từng đoạn qua `KAPPA_CEILING_PTS`, nhân `KAPPA_SAFETY_MARGIN`.
fn kappa_max_at(lambda_base: f64) -> f64 {
    let pts = &KAPPA_CEILING_PTS;
    let x = lambda_base.clamp(pts[0].0, pts[pts.len() - 1].0);
    for w in pts.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x <= x1 {
            let t = (x - x0) / (x1 - x0);
            return (y0 + t * (y1 - y0)) * KAPPA_SAFETY_MARGIN;
        }
    }
    pts[pts.len() - 1].1 * KAPPA_SAFETY_MARGIN
}

fn lerp(u: f64, lo: f64, hi: f64) -> f64 {
    lo + u * (hi - lo)
}

/// Lấy mẫu một genome tất định từ `(search_seed, trial)`.
pub fn sample_genome(search_seed: u64, trial: u64) -> KernelGenome {
    let u = |k: u64| rng_unit(search_seed, trial, k, STREAM_SEARCH);

    // param_spread có HAI ràng buộc ghép đôi, không một. Cận trên của chính nó đến từ bất
    // biến entropy: `ZoneParams::derive` nhân λ_base với `1 + (u·2−1)·param_spread`, nên
    // zone nghèo nhất chạy ở `λ_base·(1 − param_spread)`, và ĐÓ mới là đại lượng phải vượt
    // drift. Với `B_SPREAD.1 = 1.0` không ràng buộc, search đề cử được genome mà một zone
    // có λ dưới drift: zone đó ghim lại ở trần 1.0 trong khi mọi chỉ số tổng hợp vẫn đẹp,
    // và không có gì phát hiện. Chặn spread sao cho ngay cả λ_base LỚN NHẤT có thể
    // (`B_SINK.1`) vẫn giữ được bất biến, rồi mới nâng cận dưới của λ_base theo spread đã
    // rút — cùng cấu trúc "rút trước, thu hẹp sau" như cặp diffusion/spread bên dưới,
    // KHÔNG phải rút rồi loại (loại mẫu làm lệch phân bố về phía spread nhỏ).
    //
    // Nhân 0.99 để cận dưới của λ_base nằm THỰC SỰ dưới `B_SINK.1` ở mép spread, thay vì
    // trùng khít và phụ thuộc vào làm tròn dấu phẩy động.
    let spread_hi = B_SPREAD.1.min(1.0 - (DRIFT * SINK_DRIFT_MARGIN) / (B_SINK.1 * 0.99));
    let param_spread = lerp(u(7), B_SPREAD.0, spread_hi);

    // Ràng buộc GHÉP ĐÔI: cận trên thật của diffusion_rate phụ thuộc param_spread vừa rút.
    // Lấy min của cận danh nghĩa và cận ổn định để bất đẳng thức luôn giữ, thay vì rút
    // rồi loại — loại mẫu sẽ làm phân bố lệch về phía spread nhỏ.
    let stability_cap = 1.0 / ((1.0 + param_spread) * PSI_MAX);
    let diffusion_hi = B_DIFFUSION.1.min(stability_cap * 0.99);

    // λ_base trước, κ sau: cận trên của κ phụ thuộc λ_base vừa rút (hình nêm), cùng cấu
    // trúc ghép đôi thứ tự như diffusion_rate/param_spread ở trên.
    //
    // Cận dưới là cận dưới PER-ZONE quy về λ_base: cần `λ_base·(1 − spread) > DRIFT·margin`
    // ⇔ `λ_base > DRIFT·margin/(1 − spread)`. Trước đây chỗ này viết `DRIFT * 1.34` trần
    // trụi — tức bất biến chỉ được áp cho λ_base danh nghĩa, bỏ qua biến thiên theo vùng.
    let sink_lo = B_SINK.0.max(DRIFT * SINK_DRIFT_MARGIN / (1.0 - param_spread));
    let entropy_sink_rate = lerp(u(5), sink_lo, B_SINK.1);
    let coupling_hi = kappa_max_at(entropy_sink_rate).min(B_COUPLING.1);
    let entropy_order_coupling = lerp(u(6), B_COUPLING.0, coupling_hi);

    KernelGenome {
        diffusion_rate: lerp(u(0), B_DIFFUSION.0, diffusion_hi),
        entropy_coefficient: lerp(u(1), B_ENTROPY_COEF.0, B_ENTROPY_COEF.1),
        mutation_rate: lerp(u(2), B_MUTATION.0, B_MUTATION.1),
        attractor_gravity: lerp(u(3), B_GRAVITY.0, B_GRAVITY.1),
        complexity_bonus: lerp(u(4), B_COMPLEXITY.0, B_COMPLEXITY.1),
        entropy_sink_rate,
        entropy_order_coupling,
        param_spread,
        myth_decay_per_tick: lerp(u(8), B_MYTH_DECAY.0, B_MYTH_DECAY.1),
        scar_decay_per_tick: lerp(u(9), B_SCAR_DECAY.0, B_SCAR_DECAY.1),
    }
}

fn build_universe(zone_count: u32) -> UniverseState {
    let mut s = UniverseState::new(1);
    for i in 0..zone_count {
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.population_proxy = 0.4;
        z.update_material_stress();
        s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
    }
    let n = zone_count as usize;
    for i in 0..n {
        s.zones[i].neighbors = vec![((i + n - 1) % n) as u32, ((i + 1) % n) as u32];
    }
    s
}

/// Điểm trung bình của một genome trên nhiều seed thế giới — tránh chọn genome
/// chỉ tình cờ tốt với một seed.
///
/// Trả về CẢ danh sách chất lượng từng seed, không chỉ seed cuối. Trước Task 9c hàm này
/// chỉ trả `last`, nên mọi cột chỉ số trong probe là của MỘT seed trong khi cột `j` là
/// trung bình của ba — không thể dựng lại `J` từ các cột, và mọi phân tích "số hạng này
/// đóng góp bao nhiêu" phải chấp nhận sai lệch không đo được. Với `Vec` đầy đủ, probe in
/// được phân rã CHÍNH XÁC (xem `run_probe`).
fn score_genome(genome: &KernelGenome, world_seeds: &[u64], ticks: u64) -> (f64, Vec<TrajectoryQuality>) {
    let w = ObjectiveWeights::default();
    let mut total = 0.0;
    let mut all: Vec<TrajectoryQuality> = Vec::with_capacity(world_seeds.len());

    for &ws in world_seeds {
        let world = WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(ws)),
            genome: Some(genome.clone()),
            ..Default::default()
        };
        let mut state = build_universe(8);
        let q = measure(&mut state, &world, ticks);
        let j = objective(&q, &w);
        // Genome phân kỳ cho NaN/inf. Chấm -inf để nó không bao giờ thắng, và
        // không làm hỏng phép trung bình của các seed còn lại.
        total += if j.is_finite() { j } else { f64::NEG_INFINITY };
        all.push(q);
    }

    (total / world_seeds.len() as f64, all)
}

/// Điểm của `tests/heterogeneity.rs::test_zone_entropy_stays_heterogeneous_across_seeds`
/// dưới một genome cho trước — sao lại ĐÚNG giao thức của test đó, không phải giao thức
/// của `score_genome`: 10 seed (1..=10), `max_cascade = 4` (không phải 8), 2000 tick,
/// variance entropy giữa 8 zone đo ở ĐÚNG tick cuối, ngưỡng 0.05.
///
/// Trả về `(số seed đạt, variance trung bình trên 10 seed,
/// cascade_phase_entropy trung-bình-thời-gian, cascade_phase_entropy ở tick cuối)`.
fn heterogeneity_score(genome: &KernelGenome, ticks: u64) -> (u32, f64, f64, f64) {
    let mut passed = 0u32;
    let mut var_sum = 0.0;
    let mut cpe_mean_sum = 0.0;
    let mut cpe_final_sum = 0.0;
    let seeds: Vec<u64> = (1..=10).collect();

    for &seed in &seeds {
        let world = WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            genome: Some(genome.clone()),
            ..Default::default()
        };
        let mut state = build_universe(8);
        let mut cpe_sum = 0.0;
        for _ in 0..ticks {
            let idx = state.build_macro_index();
            worldos_core::cascade::tick_with_cascade(&mut state, &world, 4, Some(&idx));
            cpe_sum += worldos_core::quality::cascade_phase_shannon_entropy(&state);
        }
        let entropies: Vec<f64> = state.zones.iter().map(|z| z.state.entropy).collect();
        let n = entropies.len() as f64;
        let mean = entropies.iter().sum::<f64>() / n;
        let v = entropies.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        if v > 0.05 {
            passed += 1;
        }
        var_sum += v;
        cpe_mean_sum += cpe_sum / ticks as f64;
        cpe_final_sum += worldos_core::quality::cascade_phase_shannon_entropy(&state);
    }

    let k = seeds.len() as f64;
    (passed, var_sum / k, cpe_mean_sum / k, cpe_final_sum / k)
}

/// Khoảng cách của `local_update::tests::test_equilibrium_depends_on_organisation` dưới
/// một genome cho trước. Sao lại ĐÚNG fixture của test đó: MỘT zone, không láng giềng,
/// `state.tick()` trần (không `tick_with_cascade`), entropy khởi điểm 0.3,
/// `structured_mass` 80 (ordered) so với 20 (ragged), 2000 tick. Cần `ragged - ordered > 0.05`.
fn organisation_gap(genome: &KernelGenome, ticks: u64) -> f64 {
    let run = |structured: f64| -> f64 {
        let world = WorldConfig {
            world_id: 1,
            genome: Some(genome.clone()),
            ..Default::default()
        };
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.structured_mass = structured;
        z.entropy = 0.3;
        z.population_proxy = 0.4;
        z.update_material_stress();
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        for _ in 0..ticks {
            s.tick(&world, None);
        }
        s.zones[0].state.entropy
    };
    run(20.0) - run(80.0)
}

/// Bước 1 của Task 9b: ĐO trước khi sửa `objective()`.
///
/// In TSV ra stdout, một dòng mỗi trial, để trả lời bằng số ba câu hỏi của brief:
/// phân bố thật của `event_density`, tương quan của nó với điểm heterogeneity, và tương
/// quan của đa dạng `cascade_phase` với điểm heterogeneity.
fn run_probe(trials: u64, ticks: u64, seed_count: u64, search_seed: u64) {
    let world_seeds: Vec<u64> = (1..=seed_count).collect();
    let w = ObjectiveWeights::default();
    // `nonJ` = trung bình trên seed của (diversity + density + phase − penalty), tức TOÀN BỘ
    // `J` trừ số hạng temporal; `tv_all` = `temporal_variance` của TỪNG seed. Hai cột đó cho
    // phép dựng lại chính xác điểm của MỘT DẠNG SỐ HẠNG TEMPORAL BẤT KỲ mà không phải chạy
    // lại mô phỏng:  J'(f) = nonJ + mean_s f(tv_s).
    // Đây là thứ Task 9c cần để so các dạng ứng viên trên cả 2000 genome thay vì tại một
    // điểm — chính lỗi mà số hạng này đã mắc hai lần.
    // `collapsed` = số seed mà `measure()` gắn cờ `collapsed_to_uniform` — một bộ dò
    // "thế giới đã chết" ĐỘC LẬP với `temporal_variance` (nó đọc đa dạng KHÔNG GIAN ở đuôi
    // quỹ đạo). Task 9c dùng nó để neo đầu dưới của số hạng temporal bằng bằng chứng khác,
    // thay vì bằng một phân vị của chính đại lượng đang hiệu chuẩn.
    println!("trial\tj\tnonJ\ttv_all\tcollapsed\tevent_density\tzone_diversity\ttemporal_variance\tphase_entropy\tcpe_mean\tcpe_final\thet_pass\thet_var\thet_cpe_mean\thet_cpe_final\torg_gap\tgenome");

    for trial in 0..trials {
        let g = sample_genome(search_seed, trial);
        let (j, qs) = score_genome(&g, &world_seeds, ticks);
        let q = qs.last().copied().expect("ít nhất một world seed");
        let (hp, hv, hcm, hcf) = heterogeneity_score(&g, ticks);
        let og = organisation_gap(&g, ticks);

        // GỌI `quality::temporal_term`, không chép lại công thức. Bản round 0 chép, rồi
        // `objective()` đổi dạng và cột này trừ nhầm dạng cũ — lệch ~1,05 ngay trong cụm
        // chết. Xem doc của `quality::temporal_term`.
        let non_j: f64 = qs
            .iter()
            .map(|x| objective(x, &w) - temporal_term(x.temporal_variance, &w))
            .sum::<f64>()
            / qs.len() as f64;
        let tv_all: Vec<String> = qs.iter().map(|x| format!("{:.10}", x.temporal_variance)).collect();

        // Theo TỪNG seed, khớp một-một với `tv_all`, để ghép được cặp (tv, đã-chết-chưa)
        // ở mức quan sát chứ không mức genome.
        let collapsed: Vec<&str> = qs
            .iter()
            .map(|x| if x.collapsed_to_uniform { "1" } else { "0" })
            .collect();
        let collapsed = collapsed.join(";");

        println!(
            "{}\t{:.6}\t{:.6}\t{}\t{}\t{:.3}\t{:.6}\t{:.8}\t{:.4}\t{:.6}\t{:.6}\t{}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{}",
            trial, j, non_j, tv_all.join(";"), collapsed,
            q.event_density, q.zone_diversity, q.temporal_variance,
            q.phase_entropy, q.cascade_phase_entropy, q.cascade_phase_entropy_final,
            hp, hv, hcm, hcf, og,
            serde_json::to_string(&g).unwrap()
        );
        eprintln!("probe {}/{}", trial + 1, trials);
    }
}

fn arg_value(name: &str, default: u64) -> u64 {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn main() {
    let trials = arg_value("--trials", 200);
    let ticks = arg_value("--ticks", 2000);
    let seed_count = arg_value("--seeds", 3);
    let search_seed = arg_value("--search-seed", 20260806);

    if std::env::args().any(|a| a == "--probe") {
        run_probe(trials, ticks, seed_count, search_seed);
        return;
    }

    let world_seeds: Vec<u64> = (1..=seed_count).collect();

    let mut rows: Vec<(f64, KernelGenome, TrajectoryQuality)> = Vec::new();

    // Genome mặc định hiện hành làm baseline, luôn ở hàng đầu bảng để so.
    let baseline = KernelGenome::default();
    let (baseline_j, baseline_qs) = score_genome(&baseline, &world_seeds, ticks);
    let baseline_q = *baseline_qs.last().expect("ít nhất một world seed");

    for trial in 0..trials {
        let g = sample_genome(search_seed, trial);
        let (j, qs) = score_genome(&g, &world_seeds, ticks);
        let q = *qs.last().expect("ít nhất một world seed");
        rows.push((j, g, q));
        eprintln!("trial {}/{}  J = {:.4}", trial + 1, trials, j);
    }

    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    println!("{{");
    println!("  \"baseline\": {{ \"j\": {:.6}, \"zone_diversity\": {:.6}, \"temporal_variance\": {:.6}, \"event_density\": {:.3}, \"phase_entropy\": {:.4}, \"cascade_phase_entropy\": {:.6}, \"collapsed\": {} }},",
        baseline_j, baseline_q.zone_diversity, baseline_q.temporal_variance,
        baseline_q.event_density, baseline_q.phase_entropy, baseline_q.cascade_phase_entropy,
        baseline_q.collapsed_to_uniform);
    println!("  \"trials\": [");
    for (i, (j, g, q)) in rows.iter().enumerate() {
        let comma = if i + 1 == rows.len() { "" } else { "," };
        println!("    {{ \"j\": {:.6}, \"genome\": {}, \"zone_diversity\": {:.6}, \"temporal_variance\": {:.6}, \"event_density\": {:.3}, \"phase_entropy\": {:.4}, \"cascade_phase_entropy\": {:.6}, \"collapsed\": {} }}{}",
            j, serde_json::to_string(g).unwrap(), q.zone_diversity, q.temporal_variance,
            q.event_density, q.phase_entropy, q.cascade_phase_entropy, q.collapsed_to_uniform, comma);
    }
    println!("  ]");
    println!("}}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_genome_is_deterministic() {
        let a = sample_genome(1234, 7);
        let b = sample_genome(1234, 7);
        assert_eq!(a.diffusion_rate, b.diffusion_rate);
        assert_eq!(a.entropy_sink_rate, b.entropy_sink_rate);
        assert_eq!(a.param_spread, b.param_spread);
    }

    #[test]
    fn test_sample_genome_respects_search_bounds() {
        for trial in 0..500u64 {
            let g = sample_genome(99, trial);
            assert!((0.005..=0.25).contains(&g.diffusion_rate), "diffusion {}", g.diffusion_rate);
            assert!((0.2..=3.0).contains(&g.entropy_coefficient), "entropy_coef {}", g.entropy_coefficient);
            assert!((0.0..=0.30).contains(&g.mutation_rate), "mutation {}", g.mutation_rate);
            assert!((0.0..=3.0).contains(&g.attractor_gravity), "gravity {}", g.attractor_gravity);
            assert!((0.0..=3.0).contains(&g.complexity_bonus), "complexity {}", g.complexity_bonus);
            // Literal, not `(B_SINK.0..=B_SINK.1)`: a literal is an independent guard that
            // fails if the constant drifts. Values from the measured interior window in
            // docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md.
            assert!(
                (0.005..=0.031).contains(&g.entropy_sink_rate),
                "sink {} outside measured [0.005, 0.031]",
                g.entropy_sink_rate
            );
            // Literal, not `(B_COUPLING.0..=B_COUPLING.1)` — same reasoning as above.
            assert!(
                (0.0..=20.0).contains(&g.entropy_order_coupling),
                "coupling {} outside measured [0.0, 20.0]",
                g.entropy_order_coupling
            );
            assert!((0.0..=1.0).contains(&g.param_spread), "spread {}", g.param_spread);
            // Literals, not `B_*` — independent guards that fail if a constant drifts
            // outside the invariant windows. The windows themselves are checked by
            // `test_sampled_decay_rates_respect_every_ledger_invariant` below, which
            // reconstructs the conditions instead of comparing to any constant.
            assert!((0.98..=0.9990).contains(&g.myth_decay_per_tick), "myth {}", g.myth_decay_per_tick);
            assert!((0.9928..=0.9965).contains(&g.scar_decay_per_tick), "scar {}", g.scar_decay_per_tick);
        }
    }

    /// Bất biến SỔ SCAR/HUYỀN THOẠI: mọi genome lấy mẫu phải giữ MỌI assertion của
    /// `scar_ledger`'s ba test tiêu tán xanh — không phải chỉ cái đầu tiên cắn mình.
    ///
    /// Fix round 0 của Task 9b chỉ mã hoá vế `intensity > 0.1` và vì thế bỏ lọt vế
    /// `scars.len() == 1`; cận trên khi ấy (0.9995) để **39,4%** dải lấy mẫu vi phạm vế bị
    /// bỏ lọt — tệ hơn 13,1% của cận cũ (0.98, 0.9995) mà nó thay thế. Đó là lý do test này
    /// giờ liệt kê TỪNG assertion một cách tường minh.
    ///
    /// Ba điều kiện dựng lại ĐỘC LẬP từ phát biểu của các test kia, KHÔNG đọc
    /// `SCAR_DECAY_MIN`/`SCAR_DECAY_MAX`/`MYTH_DECAY_MAX` — nới hằng nào thì test này đỏ.
    #[test]
    fn test_sampled_decay_rates_respect_every_ledger_invariant() {
        for trial in 0..500u64 {
            let g = sample_genome(913, trial);

            // test_strong_scars_outlive_weak_ones, vế 2: `assert!(intensity > 0.1)`.
            // Scar 1.0, 299 lượt tiêu tán thuần (vòng `1..300`).
            let strong_left = g.scar_decay_per_tick.powi(299);
            assert!(
                strong_left > 0.1,
                "trial {}: scar_decay {} để scar 1.0 chỉ còn {} ở tick 299 (cần > 0.1)",
                trial,
                g.scar_decay_per_tick,
                strong_left
            );

            // test_strong_scars_outlive_weak_ones, vế 1: `assert_eq!(scars.len(), 1)`.
            // Scar yếu 0.05 phải bị SCAR_MIN_INTENSITY (0.02) cắt trong cùng 299 lượt,
            // nếu không sổ còn 2 mục. ĐÂY LÀ VẾ FIX ROUND 0 BỎ SÓT.
            let weak_left = 0.05 * g.scar_decay_per_tick.powi(299);
            assert!(
                weak_left < 0.02,
                "trial {}: scar_decay {} để scar yếu 0.05 còn {} ở tick 299 (cần < 0.02) \
                 — sổ còn 2 mục và assert_eq!(len, 1) đỏ",
                trial,
                g.scar_decay_per_tick,
                weak_left
            );

            // test_myth_belief_fades_without_new_revelations: myth 1.0, 999 tick không
            // khải lộ, phải < 0.5.
            let myth_left = g.myth_decay_per_tick.powi(999);
            assert!(
                myth_left < 0.5,
                "trial {}: myth_decay {} để myth 1.0 còn {} ở tick 999 (cần < 0.5)",
                trial,
                g.myth_decay_per_tick,
                myth_left
            );
        }
    }

    /// Bất biến cân bằng entropy, đo Ở CẤP ZONE — cấp mà kernel thật sự chạy.
    ///
    /// Bản trước khẳng định `g.entropy_sink_rate > DRIFT`. Cận dưới của `lerp` là
    /// `B_SINK.0.max(DRIFT*1.34) = 0.005`, nên vế trái luôn ≥ 0.005 và vế phải luôn 0.003:
    /// hai hằng, không thể đỏ, và nó bỏ sót đúng thứ nguy hiểm. `ZoneParams::derive` nhân
    /// λ_base với `1 + (u·2−1)·param_spread`, nên λ thật của zone nghèo nhất là
    /// `λ_base·(1 − param_spread)`. Với `B_SPREAD.1 = 1.0` và không có ràng buộc ghép đôi,
    /// search đề cử được genome mà zone đó có λ DƯỚI drift và ghim lại ở trần 1.0.
    ///
    /// Test này khẳng định cận per-zone, và dựng lại điều kiện ĐỘC LẬP (`DRIFT` trần trụi,
    /// không nhân `SINK_DRIFT_MARGIN`) chứ không đọc lại hằng mà sampler dùng — hạ margin
    /// xuống 1.0 vẫn phải xanh, nhưng bỏ ghép đôi thì đỏ.
    #[test]
    fn test_every_sampled_zone_keeps_its_sink_rate_above_drift() {
        for trial in 0..500u64 {
            let g = sample_genome(17, trial);
            let worst_zone_lambda = g.entropy_sink_rate * (1.0 - g.param_spread);
            assert!(
                worst_zone_lambda > DRIFT,
                "trial {}: λ per-zone nhỏ nhất = {} <= drift {} (λ_base {}, param_spread {}) \
                 → zone đó ghim lại ở trần 1.0",
                trial,
                worst_zone_lambda,
                DRIFT,
                g.entropy_sink_rate,
                g.param_spread
            );
        }
    }

    /// Ghép đôi λ_base × param_spread phải giữ với MỌI zone dẫn thật qua
    /// `ZoneParams::derive`, không chỉ với cận dạng đóng ở trên.
    ///
    /// Lý do có cả hai: dạng đóng giả định hệ số nhân nhỏ nhất đúng bằng `1 − spread`. Nếu
    /// `derive` đổi cách sinh hệ số (thêm chiều, đổi phân bố), dạng đóng thành sai mà vẫn
    /// xanh. Test này đọc λ mà kernel thật cấp cho zone.
    #[test]
    fn test_derived_zone_params_keep_sink_above_drift() {
        for trial in 0..60u64 {
            let g = sample_genome(23, trial);
            for z in 0..64u32 {
                let zp = worldos_core::zone_params::ZoneParams::derive(&g, 7, z);
                assert!(
                    zp.sink_rate > DRIFT,
                    "trial {} zone {}: λ dẫn được {} <= drift {} (λ_base {}, spread {})",
                    trial,
                    z,
                    zp.sink_rate,
                    DRIFT,
                    g.entropy_sink_rate,
                    g.param_spread
                );
            }
        }
    }

    /// Bất biến ổn định số GHÉP ĐÔI.
    ///
    /// Plan P2 cũ kiểm `diffusion_rate * 1.5 * psi_max < 1` với 1.5 là hằng PARAM_SPREAD.
    /// Ở P2, param_spread là chiều search thứ 8, nên hệ số nhân lớn nhất là
    /// `1 + param_spread` chứ không còn cố định — hai chiều phải bị ràng buộc CÙNG NHAU.
    #[test]
    fn test_sampled_genomes_keep_the_diffusion_scheme_stable() {
        const PSI_MAX: f64 = 2.5;
        for trial in 0..500u64 {
            let g = sample_genome(5, trial);
            let spread_max = 1.0 + g.param_spread;
            let beta_psi = g.diffusion_rate * spread_max * PSI_MAX;
            assert!(
                beta_psi < 1.0,
                "trial {}: beta*psi = {} >= 1 (diffusion {}, spread {})",
                trial,
                beta_psi,
                g.diffusion_rate,
                g.param_spread
            );
        }
    }

    /// Bất biến HÌNH NÊM: `entropy_order_coupling` KHÔNG được vượt quá cận trên đo được
    /// tại `entropy_sink_rate` tương ứng của mỗi mẫu.
    ///
    /// Bảng `MEASURED_CEILING_PTS` dưới đây là bản chép ĐỘC LẬP từ cùng tài liệu đo
    /// (`docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md`), nhưng dùng cách
    /// tính KHÁC `kappa_max_at` trong code sản xuất: lấy giá trị LỚN HƠN của hai điểm lưới
    /// kẹp quanh λ_base (không nội suy, không nhân biên an toàn) — tức một trần RỘNG RÃI
    /// HƠN cận thật sự dùng để lấy mẫu. Nếu sampler bị hỏng và quay về lấy mẫu κ đều trên
    /// cả hộp `[0, 20]` bất kể λ_base (bỏ qua hình nêm), test này vẫn phải bắt được — vì ở
    /// λ_base lớn (~0.03) trần đo được chỉ ~4-8 trong khi hộp cho tới 20.
    fn measured_kappa_ceiling(lambda_base: f64) -> f64 {
        const PTS: [(f64, f64); 14] = [
            (0.005, 20.0),
            (0.007, 20.0),
            (0.009, 16.0),
            (0.011, 14.0),
            (0.013, 10.0),
            (0.015, 10.0),
            (0.017, 8.0),
            (0.019, 6.0),
            (0.021, 6.0),
            (0.023, 6.0),
            (0.025, 4.0),
            (0.027, 4.0),
            (0.029, 4.0),
            (0.031, 4.0),
        ];
        for w in PTS.windows(2) {
            let (lo_x, lo_y) = w[0];
            let (hi_x, hi_y) = w[1];
            if lambda_base >= lo_x - 1e-9 && lambda_base <= hi_x + 1e-9 {
                return lo_y.max(hi_y);
            }
        }
        PTS[PTS.len() - 1].1
    }

    #[test]
    fn test_sampled_coupling_never_exceeds_the_measured_interior_wedge() {
        for trial in 0..500u64 {
            let g = sample_genome(31, trial);
            let ceiling = measured_kappa_ceiling(g.entropy_sink_rate);
            assert!(
                g.entropy_order_coupling <= ceiling,
                "trial {}: lambda={} kappa={} exceeds measured wedge ceiling {}",
                trial,
                g.entropy_sink_rate,
                g.entropy_order_coupling,
                ceiling
            );
        }
    }
}
