//! Cổng đo P2: hệ ghép (H, x) có điểm bất động nội trên dải λ_base × κ hay không.
//!
//! Chạy có in số:
//!   cargo test -p worldos-core --test entropy_equilibrium_grid -- --nocapture
//!
//! FIX VÒNG 1 (review tìm ra một fidelity gap Critical trong probe gốc — xem
//! docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md để biết đủ ba finding):
//!   1. `settle()` thiếu số hạng entropy vô điều kiện thứ hai (`k1 * delta_structured`,
//!      `local_update.rs:52`) — đã thêm, đúng cả số hạng lẫn thứ tự so với dòng drift.
//!   2. Lưới gốc chỉ quét vùng luôn-nội (132/132), không tìm ra biên thật. Lưới đã mở rộng
//!      đến khi cả hai loại ô suy biến (dính trần, dính sàn) đều xuất hiện, và ngưỡng
//!      `interior*4>=total` — vốn không còn ý nghĩa một khi lưới cố tình quét vào vùng suy
//!      biến — được thay bằng kiểm tra liên thông thật (flood-fill).
//!   3. Test tách-order chỉ đo "order-only separation" (order ép cứng về 0/1, lambda_base CỐ
//!      ĐỊNH). Đã thêm phép đo "realised zone separation" (lambda_base biến thiên 0.5x/1.5x
//!      theo PARAM_SPREAD của zone_params.rs, order TỰ DO theo động lực học thật).
//!
//! FIX VÒNG 2 (review chỉ ra nhãn "cận lý thuyết" ở finding 3 vòng 1 là SAI): hai số đo trong
//! `test_order_coupling_separates_organised_from_ragged` giữ cố định các biến KHÁC NHAU — một
//! cái cố định lambda_base và chỉ cho order thay đổi (ép cứng 0/1), cái kia cố định KHÔNG biến
//! nào và cho cả lambda_base (spread 0.5x/1.5x) lẫn order (theo động lực học) cùng thay đổi. Vì
//! vậy 0.281 KHÔNG phải là cận trên của 0.667 — chúng là hai đại lượng khác nhau, không so sánh
//! trực tiếp được, và việc số thứ hai lớn hơn số thứ nhất KHÔNG phải nghịch lý. Xem comment tại
//! từng test để biết biến nào cố định, biến nào tự do trong từng phép đo.

use worldos_core::constants;
use worldos_core::types::KernelGenome;

/// Mô phỏng rút gọn hai phương trình ghép nhau trong local_update.rs, tách khỏi phần còn lại
/// của kernel để cô lập câu hỏi.
///
/// Thứ tự đúng theo `local_update.rs:44-61`:
///   1. `structured` += delta_structured                      (:50-51, "Organization")
///   2. `entropy`    += k1 * delta_structured                 (:52, nguồn entropy thứ hai —
///      ĐÂY LÀ SỐ HẠNG BỊ THIẾU Ở VÒNG ĐO TRƯỚC)
///   3. `structured` -= entropy_CŨ * 0.02 * structured_CŨ      (:56, "Decay" — dùng biến cục bộ
///      `entropy`/`structured` chụp ở ĐẦU vòng lặp, tức giá trị TRƯỚC bước 1 và 2)
///   4. `entropy` = (entropy + DRIFT).clamp(...)               (:59-61, "Drift")
///
/// Dạng sink P2 (chưa cài vào kernel — đây là probe cho dạng ĐỀ XUẤT) được mô hình như thể nó
/// gắn thẳng vào dòng drift ở bước 4, tức tác động lên entropy ĐÃ CỘNG k1 ở bước 2:
///
///   entropy_after_organisation = H + k1 * delta_structured
///   H' = entropy_after_organisation * (1 - lambda(x)) + DRIFT, clamp [0,1]
///   x' = x + delta_structured - H_CŨ * 0.02 * x_CŨ, floor 0
///
/// `k1 = zp.entropy_coefficient * K1_ENTROPY_PER_STRUCTURED` biến thiên theo từng zone
/// (`zone_params.rs`, `PARAM_SPREAD = 0.5` → nhân tử zone thật nằm trong `[0.5x, 1.5x]` giá trị
/// genome). Ở đây mô hình bằng `entropy_coefficient` MẶC ĐỊNH của genome — 1.0, tức đầu KHÔNG
/// lệch của dải nhân tử zone (không phải điểm 0.5x hay 1.5x) — nhân với `K1_ENTROPY_PER_STRUCTURED`
/// đọc trực tiếp từ `constants.rs`, không hardcode số.
fn settle(lambda_base: f64, kappa: f64, ticks: u64) -> (f64, f64) {
    const DRIFT: f64 = 0.003;
    const BASE: f64 = 100.0;
    // entropy_coefficient mặc định genome = 1.0 (KernelGenome::default()); k1 thật của MỘT
    // zone cụ thể nằm trong [0.5, 1.5] lần giá trị này do PARAM_SPREAD (zone_params.rs).
    const GENOME_ENTROPY_COEFFICIENT: f64 = 1.0;
    let k1 = GENOME_ENTROPY_COEFFICIENT * constants::K1_ENTROPY_PER_STRUCTURED;

    let mut h = 0.5_f64;
    let mut x = 40.0_f64;

    for _ in 0..ticks {
        let order = (x / (BASE + 1e-6)).clamp(0.0, 1.0);
        let lambda = lambda_base * (1.0 + kappa * order);

        let extraction = (0.01_f64).min((BASE - x).max(0.0) / (BASE + 1e-6));
        let delta_structured = BASE * extraction * 0.1;

        // entropy += k1*delta_structured xảy ra TRƯỚC dòng drift, đúng thứ tự
        // local_update.rs:50-53 (organization) rồi mới tới :59-61 (drift).
        let entropy_after_organisation = h + k1 * delta_structured;
        let h_next = (entropy_after_organisation * (1.0 - lambda) + DRIFT).clamp(0.0, 1.0);

        // x dùng H và x CŨ (trước khi cập nhật tick này) — khớp biến cục bộ `entropy`/
        // `structured` trong kernel, được chụp ở đầu vòng lặp trước khi bị ghi đè.
        x = (x + delta_structured - h * 0.02 * x).max(0.0);
        h = h_next;
    }

    (h, x)
}

/// Một ô của lưới là "nội" nếu H dừng ở trong khoảng, không dính trần cũng không dính sàn.
fn is_interior(h: f64) -> bool {
    (0.02..=0.95).contains(&h)
}

/// Trọng tâm (centroid) của tập ô nội trong lưới — dùng làm "true centre" thay vì trung điểm
/// thô của dải quét (Task 8/5 cần điểm nằm SÂU trong cửa sổ, không phải trung điểm hình học của
/// dải đã quét, hai thứ này lệch nhau đáng kể một khi lưới quét cố tình vượt ra ngoài biên).
fn interior_centroid(lambdas: &[f64], kappas: &[f64], grid: &[Vec<bool>]) -> (f64, f64) {
    let mut sum_l = 0.0;
    let mut sum_k = 0.0;
    let mut n = 0usize;
    for (i, &l) in lambdas.iter().enumerate() {
        for (j, &k) in kappas.iter().enumerate() {
            if grid[i][j] {
                sum_l += l;
                sum_k += k;
                n += 1;
            }
        }
    }
    assert!(n > 0, "no interior cell to average — no window at all");
    (sum_l / n as f64, sum_k / n as f64)
}

/// Chỉ số lưới gần nhất với một giá trị thực.
fn nearest_index(values: &[f64], target: f64) -> usize {
    values
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - target).abs().partial_cmp(&(b.1 - target).abs()).unwrap())
        .unwrap()
        .0
}

/// Xây lưới is_interior đầy đủ, in ra bảng, trả về (grid, tổng ô nội, số ô dính trần, số ô
/// dính sàn).
fn build_grid(lambdas: &[f64], kappas: &[f64]) -> (Vec<Vec<bool>>, usize, usize, usize) {
    let mut grid = Vec::with_capacity(lambdas.len());
    let mut interior_total = 0usize;
    let mut ceiling_pinned = 0usize;
    let mut floor_pinned = 0usize;

    println!("lambda_base  kappa    H*        x*      interior");
    for &l in lambdas {
        let mut row = Vec::with_capacity(kappas.len());
        for &k in kappas {
            let (h, x) = settle(l, k, 5000);
            let ok = is_interior(h);
            if ok {
                interior_total += 1;
            }
            if h > 0.95 {
                ceiling_pinned += 1;
            }
            if h < 0.02 {
                floor_pinned += 1;
            }
            row.push(ok);
            println!("{:>10.4} {:>7.2} {:>9.5} {:>8.3} {}", l, k, h, x, ok);
        }
        grid.push(row);
    }

    (grid, interior_total, ceiling_pinned, floor_pinned)
}

#[test]
fn test_there_is_a_connected_interior_window_in_the_lambda_kappa_grid() {
    // Lưới ĐÃ MỞ RỘNG (fix vòng 1, finding 2) so với lưới gốc (12x11, luôn-nội 132/132):
    // lambda_base mở ra CẢ HAI hướng (xuống 0.001, lên 0.031) và kappa mở lên tới 20, đến khi
    // cả ô dính trần (H*>0.95) lẫn ô dính sàn (H*<0.02) đều xuất hiện — bằng chứng là lưới đã
    // thật sự chạm biên, không chỉ đo phần giữa luôn an toàn.
    let lambdas: Vec<f64> = (0..16).map(|i| 0.001 + i as f64 * 0.002).collect();
    let kappas: Vec<f64> = (0..11).map(|i| i as f64 * 2.0).collect();

    let (grid, interior_total, ceiling_pinned, floor_pinned) = build_grid(&lambdas, &kappas);
    let total = lambdas.len() * kappas.len();

    println!(
        "\nnội: {}/{} ô (dính trần: {}, dính sàn: {})",
        interior_total, total, ceiling_pinned, floor_pinned
    );

    // Lưới phải thật sự chạm CẢ HAI biên suy biến, nếu không "true window" ở dưới chỉ là
    // đoán, y hệt vấn đề mà review vòng 1 chỉ ra.
    assert!(
        ceiling_pinned > 0,
        "lưới không chạm biên dính trần — mở lambda_base/kappa xuống thấp hơn nữa"
    );
    assert!(
        floor_pinned > 0,
        "lưới không chạm biên dính sàn — mở lambda_base/kappa lên cao hơn nữa"
    );
    assert!(interior_total > 0, "không có ô nội nào — không có cửa sổ để báo cáo");

    // Ngưỡng CŨ (`interior*4>=total`) không còn ý nghĩa: một khi lưới cố tình quét vào vùng
    // suy biến để tìm biên thật, tỉ lệ ô-nội/tổng-ô chỉ phản ánh lưới rộng bao nhiêu, không nói
    // gì về việc vùng nội có phải MỘT cửa sổ liền hay bị vỡ thành nhiều đảo. Thay bằng kiểm tra
    // liên thông thật: flood-fill 4 hướng từ trọng tâm của vùng nội, rồi yêu cầu MỌI ô nội đều
    // reachable từ đó — đúng nghĩa "một cửa sổ nội liên thông", không phải "phần lớn ô qua".
    let (centroid_l, centroid_k) = interior_centroid(&lambdas, &kappas, &grid);
    let seed_i = nearest_index(&lambdas, centroid_l);
    let seed_j = nearest_index(&kappas, centroid_k);
    println!(
        "\ntrọng tâm vùng nội (true centre): lambda_base ≈ {:.5}, kappa ≈ {:.3}",
        centroid_l, centroid_k
    );
    println!(
        "ô lưới gần trọng tâm nhất: lambda_base = {:.4}, kappa = {:.2}",
        lambdas[seed_i], kappas[seed_j]
    );
    assert!(
        grid[seed_i][seed_j],
        "ô gần trọng tâm nhất ({:.4}, {:.2}) lại KHÔNG nội — trọng tâm rơi ra ngoài cửa sổ",
        lambdas[seed_i],
        kappas[seed_j]
    );

    let mut visited = vec![vec![false; kappas.len()]; lambdas.len()];
    let mut stack = vec![(seed_i, seed_j)];
    let mut reached = 0usize;
    while let Some((i, j)) = stack.pop() {
        if visited[i][j] {
            continue;
        }
        visited[i][j] = true;
        reached += 1;
        let deltas: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (di, dj) in deltas {
            let ni = i as i32 + di;
            let nj = j as i32 + dj;
            if ni >= 0 && (ni as usize) < lambdas.len() && nj >= 0 && (nj as usize) < kappas.len()
            {
                let (ni, nj) = (ni as usize, nj as usize);
                if grid[ni][nj] && !visited[ni][nj] {
                    stack.push((ni, nj));
                }
            }
        }
    }

    println!(
        "thành phần liên thông từ trọng tâm: {}/{} ô nội reachable",
        reached, interior_total
    );
    assert_eq!(
        reached, interior_total,
        "vùng nội bị VỠ: chỉ {}/{} ô nội reachable từ trọng tâm — không phải một cửa sổ liền, \
         DỪNG và thiết kế lại dạng hàm",
        reached, interior_total
    );
}

/// Điều kiện then chốt cho test thứ ba của P1: zone tổ chức tốt phải dừng ở
/// entropy THẤP HƠN zone tồi.
///
/// Đo HAI đại lượng khác nhau, đặt tên rõ để không lẫn (fix vòng 2 — vòng 1 gọi số đo thứ nhất
/// là "cận lý thuyết"/"bound" của số đo thứ hai, ĐIỀU ĐÓ SAI):
///   - "order-only separation" — lambda_base CỐ ĐỊNH ở 0.008, chỉ order bị ép cứng 0/1. Cô lập
///     một mình hiệu ứng kappa/order, không cho lambda_base biến thiên.
///   - "realised zone separation" — lambda_base biến thiên 0.5x/1.5x (PARAM_SPREAD của
///     zone_params.rs), order TỰ DO theo động lực học đầy đủ của hệ ghép, không bị ép.
/// Hai phép đo giữ cố định các biến KHÁC NHAU nên KHÔNG so sánh trực tiếp được: cái đầu không
/// phải "cận trên" của cái sau. Việc "realised" > "order-only" không phải nghịch lý — chúng trả
/// lời hai câu hỏi khác nhau (một mình kappa tách được bao nhiêu, so với lambda_base spread +
/// kappa cùng tách được bao nhiêu).
#[test]
fn test_order_coupling_separates_organised_from_ragged() {
    let lambda = 0.008;
    let kappa = 3.0;

    // "order-only separation": lambda_base CỐ ĐỊNH, order ép cứng 0.0/1.0, bỏ qua động lực học
    // riêng của x. Đo một mình hiệu ứng kappa/order tại một lambda_base — KHÔNG phải mức một
    // zone thật đạt tới: ở chính (lambda_base, kappa) này, hệ ghép đầy đủ tự ổn định ở
    // order ≈ 0.22 (xem settle() bên dưới), không gần đầu nào của [0,1].
    let (h_ragged_order_only, _) = settle_fixed_order(lambda, kappa, 0.0, 5000);
    let (h_organised_order_only, _) = settle_fixed_order(lambda, kappa, 1.0, 5000);
    let order_only_gap = h_ragged_order_only - h_organised_order_only;
    println!(
        "[order-only separation, lambda_base CỐ ĐỊNH=0.008, order ép cứng 0/1] ragged H* = {:.6}, organised H* = {:.6}, gap = {:.6}",
        h_ragged_order_only, h_organised_order_only, order_only_gap
    );
    assert!(
        h_organised_order_only < h_ragged_order_only - 0.05,
        "tổ chức không kéo entropy xuống đủ (order-only separation): {} vs {}",
        h_organised_order_only,
        h_ragged_order_only
    );

    // "realised zone separation": hai zone cùng chia sẻ lambda_base genome nhưng khác nhau đúng
    // bằng biên độ mà zone_params.rs áp cho entropy_coefficient hôm nay (và một thay đổi kernel
    // sau này sẽ áp tương tự cho entropy_sink_rate) — PARAM_SPREAD = 0.5 nghĩa là nhân tử zone
    // nằm trong [0.5x, 1.5x] giá trị genome. Ở đây CẢ lambda_base LẪN order đều được thả tự do
    // (order chạy theo động lực học đầy đủ của x, không bị ép) — đúng như một zone thật, và vì
    // vậy đo một đại lượng KHÁC với order-only ở trên, không phải một phiên bản "thật hơn" của
    // cùng một con số.
    let (h_low_zone, x_low) = settle(lambda * 0.5, kappa, 5000);
    let (h_high_zone, x_high) = settle(lambda * 1.5, kappa, 5000);
    let realised_gap = h_low_zone - h_high_zone;
    println!(
        "[realised zone separation, lambda_base spread 0.5x/1.5x, order TỰ DO] zone-yếu H* = {:.6} (order={:.4}), \
         zone-mạnh H* = {:.6} (order={:.4}), gap = {:.6}",
        h_low_zone,
        x_low / 100.0,
        h_high_zone,
        x_high / 100.0,
        realised_gap
    );
    println!(
        "GHI CHÚ: order-only separation ({:.6}) và realised zone separation ({:.6}) giữ cố định \
         các biến KHÁC NHAU (lambda_base cố định vs. lambda_base+order cùng tự do) nên KHÔNG so \
         sánh trực tiếp được — số thứ hai lớn hơn số thứ nhất KHÔNG phải nghịch lý, chỉ là hai \
         câu hỏi khác nhau.",
        order_only_gap, realised_gap
    );
    if realised_gap < 0.05 {
        println!(
            "GHI CHÚ THÊM: realised gap ({:.6}) nhỏ hơn ngưỡng 0.05 dùng cho order-only — đây là \
             thông tin cho Task 5, KHÔNG phải một assert thất bại ở đây.",
            realised_gap
        );
    }
}

/// Bản `settle` với `order` giữ cố định — cô lập ảnh hưởng của kappa khỏi động lực học của x.
/// Dùng riêng cho phép đo "order-only separation" ở trên (lambda_base cố định, chỉ order bị ép);
/// KHÔNG có số hạng k1 vì order không tự do biến thiên nên không có "delta_structured" thật để
/// tính k1*delta_structured từ đó.
fn settle_fixed_order(lambda_base: f64, kappa: f64, order: f64, ticks: u64) -> (f64, f64) {
    const DRIFT: f64 = 0.003;
    let lambda = lambda_base * (1.0 + kappa * order);
    let mut h = 0.5_f64;
    for _ in 0..ticks {
        h = (h + DRIFT - lambda * h).clamp(0.0, 1.0);
    }
    (h, order)
}

/// Bất biến bắt buộc: lambda PER-ZONE phải lớn hơn drift, nếu không H* >= 1 và ta lại về trần.
#[test]
fn test_sink_rate_must_exceed_drift() {
    let g = KernelGenome::default();

    // Bản trước bọc khẳng định này trong `if g.entropy_sink_rate > 0.0`, kèm chú thích
    // "mặc định là 0.0 (sink tắt)". Cả hai đã sai từ Task 5: mặc định là 0.0307. Hệ quả
    // nghiêm trọng hơn cái chú thích lạc hậu — nếu mặc định TỤT LẠI về 0.0 (đúng chế độ
    // hỏng mà C1 vừa tìm thấy trên đường HTTP), test này XANH BẰNG CÁCH BỎ QUA. Một guard
    // tự tắt khi thứ nó canh hỏng thì không phải guard.
    //
    // Và cận phải là cận PER-ZONE: `ZoneParams::derive` nhân λ_base với
    // `1 + (u·2−1)·param_spread`, nên zone nghèo nhất chạy ở `λ_base·(1 − param_spread)`.
    let worst_zone_lambda = g.entropy_sink_rate * (1.0 - g.param_spread);
    assert!(
        worst_zone_lambda > 0.003,
        "λ per-zone nhỏ nhất = {} <= drift 0.003 → cân bằng nằm ngoài [0,1] \
         (λ_base {}, param_spread {})",
        worst_zone_lambda,
        g.entropy_sink_rate,
        g.param_spread
    );

    // Lưới của test chính (fix vòng 1) CỐ TÌNH quét cả lambda_base <= drift (xuống tới 0.001)
    // để tìm biên dính-trần thật — những ô đó ĐƯỢC KỲ VỌNG suy biến, không phải vi phạm bất
    // biến. Bất biến chỉ cần giữ ở ĐIỂM VẬN HÀNH được đề xuất: trọng tâm của cửa sổ nội thật,
    // tính lại y hệt cách test chính tính (không hardcode một số để tránh lệch nhau).
    let lambdas: Vec<f64> = (0..16).map(|i| 0.001 + i as f64 * 0.002).collect();
    let kappas: Vec<f64> = (0..11).map(|i| i as f64 * 2.0).collect();
    let mut grid = Vec::with_capacity(lambdas.len());
    for &l in &lambdas {
        let mut row = Vec::with_capacity(kappas.len());
        for &k in &kappas {
            let (h, _) = settle(l, k, 5000);
            row.push(is_interior(h));
        }
        grid.push(row);
    }
    let (centroid_l, _centroid_k) = interior_centroid(&lambdas, &kappas, &grid);
    assert!(
        centroid_l > 0.003,
        "trọng tâm lambda_base {} <= drift 0.003 → điểm vận hành đề xuất vi phạm bất biến",
        centroid_l
    );
}
