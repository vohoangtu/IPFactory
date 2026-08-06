//! Cổng đo P2: hệ ghép (H, x) có điểm bất động nội trên dải λ_base × κ hay không.
//!
//! Chạy có in số:
//!   cargo test -p worldos-core --test entropy_equilibrium_grid -- --nocapture

use worldos_core::types::KernelGenome;

/// Mô phỏng rút gọn đúng hai phương trình ghép nhau trong local_update.rs,
/// tách khỏi phần còn lại của kernel để cô lập câu hỏi.
///
/// H' = H + drift - lambda(x) * H          (dạng hàm P2)
/// x' = x + base*extraction*0.1 - H*0.02*x (đúng local_update.rs:50-57)
fn settle(lambda_base: f64, kappa: f64, ticks: u64) -> (f64, f64) {
    const DRIFT: f64 = 0.003;
    const BASE: f64 = 100.0;

    let mut h = 0.5_f64;
    let mut x = 40.0_f64;

    for _ in 0..ticks {
        let order = (x / (BASE + 1e-6)).clamp(0.0, 1.0);
        let lambda = lambda_base * (1.0 + kappa * order);

        let extraction = (0.01_f64).min((BASE - x).max(0.0) / (BASE + 1e-6));
        let delta_structured = BASE * extraction * 0.1;

        let h_next = (h + DRIFT - lambda * h).clamp(0.0, 1.0);
        x = (x + delta_structured - h * 0.02 * x).max(0.0);
        h = h_next;
    }

    (h, x)
}

/// Một ô của lưới là "nội" nếu H dừng ở trong khoảng, không dính trần cũng không dính sàn.
fn is_interior(h: f64) -> bool {
    (0.02..=0.95).contains(&h)
}

#[test]
fn test_there_is_a_connected_interior_window_in_the_lambda_kappa_grid() {
    let lambdas: Vec<f64> = (0..12).map(|i| 0.004 + i as f64 * 0.001).collect();
    let kappas: Vec<f64> = (0..11).map(|i| i as f64 * 0.5).collect();

    let mut interior = 0usize;
    let mut total = 0usize;

    println!("lambda_base  kappa    H*        x*      interior");
    for &l in &lambdas {
        for &k in &kappas {
            let (h, x) = settle(l, k, 5000);
            total += 1;
            let ok = is_interior(h);
            if ok {
                interior += 1;
            }
            println!("{:>10.4} {:>7.2} {:>9.5} {:>8.3} {}", l, k, h, x, ok);
        }
    }

    println!("\nnội: {}/{} ô", interior, total);
    assert!(
        interior * 4 >= total,
        "chỉ {}/{} ô cho cân bằng nội — dải tham số không dùng được, DỪNG và thiết kế lại dạng hàm",
        interior,
        total
    );
}

/// Điều kiện then chốt cho test thứ ba của P1: zone tổ chức tốt phải dừng ở
/// entropy THẤP HƠN zone tồi, với cùng lambda_base.
#[test]
fn test_order_coupling_separates_organised_from_ragged() {
    let lambda = 0.008;
    let kappa = 3.0;

    // Zone "tồi": ép order về 0 bằng cách cho x xuất phát từ 0 và không tích luỹ.
    let (h_ragged, _) = settle_fixed_order(lambda, kappa, 0.0, 5000);
    let (h_organised, _) = settle_fixed_order(lambda, kappa, 1.0, 5000);

    println!("ragged H* = {:.6}, organised H* = {:.6}", h_ragged, h_organised);
    assert!(
        h_organised < h_ragged - 0.05,
        "tổ chức không kéo entropy xuống đủ: {} vs {}",
        h_organised,
        h_ragged
    );
}

/// Bản `settle` với `order` giữ cố định — cô lập ảnh hưởng của kappa khỏi động lực học của x.
fn settle_fixed_order(lambda_base: f64, kappa: f64, order: f64, ticks: u64) -> (f64, f64) {
    const DRIFT: f64 = 0.003;
    let lambda = lambda_base * (1.0 + kappa * order);
    let mut h = 0.5_f64;
    for _ in 0..ticks {
        h = (h + DRIFT - lambda * h).clamp(0.0, 1.0);
    }
    (h, order)
}

/// Bất biến bắt buộc: lambda_base phải lớn hơn drift, nếu không H* >= 1 và ta lại về trần.
#[test]
fn test_sink_rate_must_exceed_drift() {
    let g = KernelGenome::default();
    // Mặc định là 0.0 (sink tắt) nên bất biến này chỉ áp khi sink được bật.
    if g.entropy_sink_rate > 0.0 {
        assert!(
            g.entropy_sink_rate > 0.003,
            "entropy_sink_rate {} <= drift 0.003 → cân bằng nằm ngoài [0,1]",
            g.entropy_sink_rate
        );
    }
    // Và với mọi lambda dùng trong lưới, bất biến phải giữ.
    for i in 0..12 {
        let l = 0.004 + i as f64 * 0.001;
        assert!(l > 0.003, "lambda {} trong lưới vi phạm lambda > drift", l);
    }
}
