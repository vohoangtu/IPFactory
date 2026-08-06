//! Bộ đo chất lượng quỹ đạo mô phỏng.
//!
//! WorldOS là mô hình hiện tượng luận: không hiệu chuẩn theo hiện thực được, nhưng hoàn
//! toàn hiệu chuẩn theo **phân bố câu chuyện mong muốn** được. Module này định lượng
//! "câu chuyện tốt" để vòng search ở `bin/calibrate.rs` có thứ để tối ưu.

use std::collections::BTreeMap;

use crate::cascade::{tick_with_cascade, SimEvent};
use crate::types::{CascadePhase, CivilizationPhase, UniverseState, WorldConfig};

/// Số tick cuối dùng để phát hiện hội tụ về đồng nhất.
const UNIFORMITY_WINDOW: u64 = 500;
/// Ngưỡng phương sai dưới đó coi như đã hội tụ.
const UNIFORMITY_EPSILON: f64 = 0.001;

/// `temporal_variance` tại ĐIỂM GIỮA của ranh giới đóng-băng/còn-sống, đo được.
///
/// # Vì sao là một CÁI GỐI trên thang log, không phải một hệ số nhân
///
/// Số hạng temporal đã sai thang HAI LẦN, và cả hai lần vì cùng một lý do: thang được đặt
/// từ MỘT ĐIỂM THAM CHIẾU. Task 7 lấy `tanh(tv·100)` (quá nhỏ: đóng góp 0,03–0,30 so với
/// diversity 0,40–1,85), rồi sửa thành `tanh(tv·2000)` bằng cách giải
/// `3·tanh(k·1,83e-4) = 1,0`. Task 9c đo lại chính cái fixture sinh ra `1,83e-4` đó
/// (`ring(5, 9)`, genome mặc định) và thấy nó **giờ cho `1,47e-1`** — cao gấp **800 lần**,
/// vì genome mặc định đã đổi BA lần kể từ Task 7 (Task 9, Task 9b round 0, Task 9b fix
/// round 1). Điểm neo đã đi mất từ lâu.
///
/// Tệ hơn: dưới genome hiện hành, `1,83e-4` KHÔNG PHẢI là biên độ của một thế giới sống.
/// Mọi fixture quanh biên độ đó (`ring(8,7)` = 1,81e-4; `ring(5,7)` = 1,90e-4) là thế giới
/// **CHẾT**: `phase_entropy` đúng bằng 0 (sau 2000 tick không zone nào rời Tribal) và chênh
/// lệch entropy giữa các zone ≤ 0,047. Thang 2000 được hiệu chỉnh để một thế giới chết ăn
/// 1,05 điểm.
///
/// **Phát biểu này CÓ ĐIỀU KIỆN theo genome, và điều kiện đó quan trọng.** Ánh xạ
/// `tv` ↔ sống/chết không bất biến: hàng baseline của Task 9b §6 (genome Task 9, cùng
/// fixture 8 zone) có `tv = 0,000271` NHƯNG `phase_entropy = 0,3138` — tức sống theo chính
/// chỉ số phân loại ở đây, mà lại nằm DƯỚI gối và chỉ nhận 0,33/3,0. Nói cách khác gối này
/// hiệu lực **dưới `KernelGenome::default()` hiện hành**, không phải một hằng số của động
/// lực học. Đó chính là kiểu trôi đã giết điểm neo của Task 7, nên nó được CHỐT bằng
/// `test_the_measured_anchors_still_straddle_the_knee_under_the_default_genome`, test này
/// đo lại hai fixture neo mỗi lần chạy suite và đỏ nếu chúng đổi phía.
///
/// # Neo HAI ĐẦU, từ bằng chứng độc lập, không từ phân vị của chính đại lượng này
///
/// Quét fixture `ring(n, seed)` với n ∈ {4,5,8} × seed ∈ {1,2,3,5,7,9,11,17,42} dưới genome
/// mặc định hiện hành, 2000 tick, rồi phân loại:
///
/// | tv | chênh entropy không gian | `phase_entropy` | \|Δentropy\|/tick | kết luận |
/// |---|---|---|---|---|
/// | 1,36e-4 (genome sàn của search) | 0,013 | 0,000 | 6,1e-4 | chết |
/// | 1,81e-4 (`ring(8,7)`) | 0,047 | 0,000 | 9,9e-4 | chết |
/// | **1,901569e-4 (`ring(5,7)`)** | 0,042 | 0,000 | 1,3e-3 | **TRẦN CHẾT** |
/// | **9,954947e-4 (`ring(4,42)`)** | 0,411 | 0,314 | 1,5e-3 | **SÀN SỐNG** |
/// | 1,38e-3 (`ring(5,5)`) | 0,453 | 0,279 | 5,1e-3 | sống |
/// | 7,25e-3 (`ring(8,11)`) | 0,927 | 0,387 | 6,7e-3 | sống |
///
/// **Đúng HAI chỉ số phân loại ở ranh giới**, không phải ba: chênh entropy không gian
/// (0,042 so với 0,411) và `phase_entropy` (0,000 so với 0,314). `|Δentropy|/tick` tách tốt
/// trên TOÀN dải (6,1e-4 ở sàn so với 1,9e-2 ở genome hiện hành) nhưng tại đúng hai neo nó
/// đọc 1,3e-3 so với 1,5e-3 — không phân biệt được gì, nên không được tính là bằng chứng.
///
/// Và một ràng buộc phải nói thẳng: `phase_entropy` KHÔNG độc lập với `J` — nó là số hạng
/// `phase` với trọng số 1,5. Nên "chỉ số phân loại" ở đây chỉ độc lập với
/// `temporal_variance`, không độc lập với hàm mục tiêu. Đây cũng là một phần lời giải thích
/// vì sao số hạng temporal TRƠ: `J` đã tự phạt thế giới chết 0,87 điểm qua chính
/// `phase_entropy` = 0 trước khi số hạng temporal nói gì.
///
/// Ranh giới nằm gọn trong `(1,901569e-4, 9,954947e-4)`. Gối = trung bình NHÂN của hai đầu
/// = `4,3509e-4` → làm tròn `4,35e-4`. Đây là neo hai đầu bằng hai lớp bằng chứng khác nhau,
/// không phải một điểm.
///
/// Kiểm chéo độc lập trên 6000 quan sát của probe (`--probe`, 2 search seed × 1000 trial ×
/// 3 world seed): tỉ lệ quan sát bị `collapsed_to_uniform` (bộ dò dùng đa dạng KHÔNG GIAN,
/// hoàn toàn không đọc `temporal_variance`) là 0,89 ở bin `10^-4,0`, 0,53 ở `10^-3,8`, rơi
/// xuống 0,03–0,15 từ `10^-2,6` trở lên. Bộ dò đó nhiễu (nó vẫn nổ 7–8% ngay trong mode
/// trên) nên chỉ dùng làm kiểm chéo, không làm neo — nhưng hướng của nó khớp.
const TEMPORAL_KNEE: f64 = 4.35e-4;

/// Bề rộng chuyển tiếp, tính bằng ĐƠN VỊ LOG TỰ NHIÊN quanh `TEMPORAL_KNEE`.
///
/// Chọn để số hạng đạt trong vòng 5% của hai đầu tại đúng hai neo đo được:
/// `ln(9,954947e-4 / 4,35e-4) / atanh(0,95) = 0,82767 / 1,83178 = 0,45196` → `0,45`.
///
/// Nghĩa là: tại trần chết `1,901569e-4` số hạng cho **0,0740**, tại sàn sống `9,954947e-4`
/// cho **2,9262** — chênh 2,85 trên tổng biên độ 3,0. Thang cũ cho 1,0889 và 2,8902, tức
/// thế giới chết vẫn giữ 36% số hạng.
const TEMPORAL_LOG_WIDTH: f64 = 0.45;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrajectoryQuality {
    /// Phương sai KHÔNG GIAN trung bình (entropy, knowledge_frontier, civ power, myth_belief).
    pub zone_diversity: f64,
    /// Phương sai THEO THỜI GIAN của entropy trong từng zone, trung bình trên các zone.
    ///
    /// Không có chỉ số này thì một thế giới đóng băng — mỗi zone ngồi im ở một cân bằng
    /// khác nhau — đạt điểm đa dạng cao mà không có gì xảy ra. Xem spec §4 R1.
    pub temporal_variance: f64,
    /// Số sự kiện cascade + black swan trên 1000 tick.
    pub event_density: f64,
    /// Entropy Shannon chuẩn hoá của phân bố CivilizationPhase, ∈ [0, 1].
    pub phase_entropy: f64,
    /// Entropy Shannon chuẩn hoá của phân bố `CascadePhase` giữa các zone, TRUNG BÌNH
    /// theo thời gian, ∈ [0, 1]. Xem `cascade_phase_shannon_entropy`.
    pub cascade_phase_entropy: f64,
    /// Cùng đại lượng nhưng đo ở ĐÚNG tick cuối. Giữ lại vì đây là thứ
    /// `tests/heterogeneity.rs` thực sự đọc; xem task-9b-report.md Bước 1.
    pub cascade_phase_entropy_final: f64,
    /// Quỹ đạo đã hội tụ về trạng thái đồng nhất chưa.
    pub collapsed_to_uniform: bool,
    pub final_tick: u64,
}

pub fn variance(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n
}

/// Phương sai không gian trung bình trên bốn trường.
///
/// `myth_belief` có mặt vì đó là trường duy nhất P1 CHỨNG MINH được có biến thiên không
/// gian thật (0.013–0.026 giữa các zone sau khi vòng scar-myth thành chu kỳ).
fn spatial_diversity(state: &UniverseState) -> f64 {
    let e: Vec<f64> = state.zones.iter().map(|z| z.state.entropy).collect();
    let k: Vec<f64> = state.zones.iter().map(|z| z.state.knowledge_frontier).collect();
    let p: Vec<f64> = state.zones.iter().map(|z| z.state.civ_fields.power).collect();
    let m: Vec<f64> = state.zones.iter().map(|z| z.state.cultural.myth_belief).collect();
    (variance(&e) + variance(&k) + variance(&p) + variance(&m)) / 4.0
}

fn phase_shannon_entropy(state: &UniverseState) -> f64 {
    if state.zones.is_empty() {
        return 0.0;
    }
    // BTreeMap, not HashMap: iteration order must be fixed by the key (CivilizationPhase's
    // declared Ord), not by per-process hasher state. Two `measure()` calls with identical
    // seeds otherwise fold `counts.values().sum()` over different orderings and can disagree
    // in a low-order bit, which breaks the determinism this whole module promises.
    let mut counts: BTreeMap<CivilizationPhase, usize> = BTreeMap::new();
    for z in &state.zones {
        *counts.entry(z.state.phase).or_insert(0) += 1;
    }
    let n = state.zones.len() as f64;
    let h: f64 = counts
        .values()
        .map(|&c| {
            let p = c as f64 / n;
            -p * p.ln()
        })
        .sum();
    // Chuẩn hoá theo ln(6) — số pha tối đa.
    (h / 6f64.ln()).clamp(0.0, 1.0)
}

/// Entropy Shannon chuẩn hoá của phân bố `CascadePhase` giữa các zone, ∈ [0, 1].
///
/// Khác `phase_shannon_entropy` ở TRƯỜNG được đọc, và đó chính là điểm: hàm kia đọc
/// `z.state.phase` (`CivilizationPhase`: Tribal/Agrarian/…), còn cơ chế sinh ra đa dạng
/// entropy không gian là `z.state.cascade_phase` (`CascadePhase`: Normal/Famine/Riots/
/// Collapse) — xem `tests/heterogeneity.rs` và task-9b-report.md.
///
/// `BTreeMap` chứ không `HashMap`, cùng lý do như `phase_shannon_entropy`: thứ tự duyệt
/// phải do `Ord` của khoá quyết định, không do trạng thái hasher của tiến trình, nếu không
/// phép cộng số thực bên dưới không tái lập bit-for-bit giữa hai lần chạy cùng seed.
///
/// # Đây là CHỈ SỐ CHẨN ĐOÁN, KHÔNG phải số hạng của `objective()` — và đó là kết luận đo được
///
/// Plan Task 9b giả thuyết rằng đa dạng `cascade_phase` là cơ chế sinh ra đa dạng entropy
/// không gian, nên `J` cần một số hạng thưởng cho nó. Bước 1 của task đó đã đo giả thuyết
/// này trên 2000 genome (2 search seed độc lập × 1000 trial) và **bác bỏ nó trên hai trục
/// độc lập**:
///
/// 1. **Không phải chiều mới.** `cascade_phase_entropy` trung bình theo thời gian tương quan
///    với `event_density` ở mức Pearson +0.984 / Spearman +0.995 (seed 20260806) và
///    +0.983 / +0.994 (seed 777001). Nó KHÔNG mang thông tin nào ngoài `event_density` —
///    thêm nó vào `J` gần như đúng bằng nới lỏng số hạng density, chỉ khác cái tên.
/// 2. **Tương quan SAI DẤU với thứ nó lẽ ra phải thưởng.** Với điểm của
///    `tests/heterogeneity.rs::test_zone_entropy_stays_heterogeneous_across_seeds`
///    (số seed đạt trên 10): Pearson −0.178 / Spearman −0.122 (seed 1), −0.146 / −0.106
///    (seed 2). Quan hệ thật là hình chuông ngược yếu — đỉnh ở cpe ∈ [0.014, 0.067], rơi về
///    ~0.01 khi cpe > 0.44 — chứ không đơn điệu tăng.
///
/// Ngược lại, `phase_shannon_entropy` — trường mà chẩn đoán Task 9 gạt đi là "không liên
/// quan" — lại là biến DỰ BÁO HẠNG MẠNH NHẤT của variance heterogeneity trong cả bộ đo
/// (Spearman +0.691 / +0.656). Giữ hàm này ở đây để kết luận phủ định trên KIỂM CHỨNG LẠI
/// được, không phải để dùng vào chấm điểm.
pub fn cascade_phase_shannon_entropy(state: &UniverseState) -> f64 {
    if state.zones.is_empty() {
        return 0.0;
    }
    let mut counts: BTreeMap<CascadePhase, usize> = BTreeMap::new();
    for z in &state.zones {
        *counts.entry(z.state.cascade_phase).or_insert(0) += 1;
    }
    let n = state.zones.len() as f64;
    let h: f64 = counts
        .values()
        .map(|&c| {
            let p = c as f64 / n;
            -p * p.ln()
        })
        .sum();
    // Chuẩn hoá theo ln(4) — CascadePhase có đúng 4 biến thể.
    (h / 4f64.ln()).clamp(0.0, 1.0)
}

fn is_cascade_or_shock(e: &SimEvent) -> bool {
    matches!(
        e,
        SimEvent::Famine
            | SimEvent::Riots
            | SimEvent::Collapse
            | SimEvent::Crisis
            | SimEvent::MetaCycle
            | SimEvent::BlackSwanMeteor
            | SimEvent::BlackSwanPlague
            | SimEvent::BlackSwanProphet
    )
}

/// Chạy `ticks` tick và trả về bộ chỉ số chất lượng.
pub fn measure(state: &mut UniverseState, world: &WorldConfig, ticks: u64) -> TrajectoryQuality {
    let zone_count = state.zones.len();
    let mut event_count = 0u64;
    let mut diversity_sum = 0.0;
    let mut tail_diversity: Vec<f64> = Vec::new();
    let mut per_zone_series: Vec<Vec<f64>> = vec![Vec::new(); zone_count];
    let mut cascade_entropy_sum = 0.0;

    for t in 0..ticks {
        let idx = state.build_macro_index();
        let events = tick_with_cascade(state, world, 8, Some(&idx));
        event_count += events.iter().filter(|e| is_cascade_or_shock(e)).count() as u64;

        cascade_entropy_sum += cascade_phase_shannon_entropy(state);

        let d = spatial_diversity(state);
        diversity_sum += d;
        if ticks >= UNIFORMITY_WINDOW && t >= ticks - UNIFORMITY_WINDOW {
            tail_diversity.push(d);
        }
        for (i, z) in state.zones.iter().enumerate() {
            if i < zone_count {
                per_zone_series[i].push(z.state.entropy);
            }
        }
    }

    let mean_tail = if tail_diversity.is_empty() {
        f64::INFINITY
    } else {
        tail_diversity.iter().sum::<f64>() / tail_diversity.len() as f64
    };

    let temporal_variance = if zone_count == 0 {
        0.0
    } else {
        per_zone_series.iter().map(|s| variance(s)).sum::<f64>() / zone_count as f64
    };

    TrajectoryQuality {
        zone_diversity: if ticks > 0 { diversity_sum / ticks as f64 } else { 0.0 },
        temporal_variance,
        event_density: if ticks > 0 {
            event_count as f64 * 1000.0 / ticks as f64
        } else {
            0.0
        },
        phase_entropy: phase_shannon_entropy(state),
        cascade_phase_entropy: if ticks > 0 { cascade_entropy_sum / ticks as f64 } else { 0.0 },
        cascade_phase_entropy_final: cascade_phase_shannon_entropy(state),
        collapsed_to_uniform: mean_tail < UNIFORMITY_EPSILON,
        final_tick: ticks,
    }
}

/// Trọng số của hàm mục tiêu. Đây là chỗ mã hoá "câu chuyện thế nào là hay" —
/// chỉnh ở đây, không chỉnh hằng số động lực học.
#[derive(Debug, Clone, Copy)]
pub struct ObjectiveWeights {
    pub diversity: f64,
    /// Trọng số cho biến động theo thời gian. Không có nó thì một thế giới đóng băng
    /// ở cân bằng ăn điểm ngang một thế giới còn sống — xem spec §4 R1.
    pub temporal: f64,
    pub event_density: f64,
    pub phase_entropy: f64,
    pub uniformity_penalty: f64,
    /// Số sự kiện mong muốn trên 1000 tick.
    ///
    /// KHÔNG có số hạng `cascade_phase_entropy` ở đây, dù plan Task 9b đề xuất một số hạng
    /// như thế. Bước 1 của task đó ĐO và BÁC BỎ giả thuyết: xem ghi chú trên
    /// `cascade_phase_shannon_entropy` và task-9b-report.md.
    pub target_event_density: f64,
}

impl Default for ObjectiveWeights {
    fn default() -> Self {
        Self {
            diversity: 4.0,
            temporal: 3.0,
            event_density: 1.0,
            phase_entropy: 1.5,
            uniformity_penalty: 2.0,
            // ĐO mà ra, không đặt tay. Giá trị cũ 20.0 là con số plan-author viết theo trực
            // giác "~1 sự kiện mỗi 50 tick" và chưa từng đối chiếu với thứ hệ thống thật sự
            // sinh ra. Task 9b Bước 1 chấm 2000 genome (2 search seed độc lập × 1000 trial,
            // 8 zone × 2000 tick × 3 world seed mỗi trial) và đo dải `event_density` khả dĩ
            // là [31.0, 3881.0], trung vị 474.2 — **0/2000 trial rơi xuống dưới 20.0**.
            // Nghĩa là "phạt hai đầu" quanh 20.0 trên thực tế là phạt MỘT đầu: nó đơn điệu
            // giảm trên toàn miền khả dĩ. Đó cũng là số hạng LỚN NHẤT của J (biên độ 4.80 so
            // với diversity 1.24, phase 0.87, temporal 2.20-nhưng-bão-hoà), nên gradient sai
            // đó át phần còn lại — nghịch đảo của lỗi Task 7 (ở đó số hạng quá NHỎ để nghe
            // thấy). Số liệu trên được ĐO LẠI ở fix round 1 sau khi cận `scar_decay`/
            // `myth_decay` đổi, và không xê dịch một chữ số nào — xem ghi chú ở cuối.
            //
            // 361.0 = đỉnh của TỔNG BA SỐ HẠNG KHÔNG-DENSITY của chính J
            // (diversity + temporal + phase), đo trên 20 log-bin gộp 2000 mẫu: đạt 3.5093
            // tại bin có trung bình nhân `ed_geo = 361.2`, so với 1.11 ở bin thấp nhất và
            // ~3.30 trên cả đuôi trên. Đây là lập luận CHỊU LỰC, và nó nội tại hàm mục tiêu:
            // nó nói "thế giới đáng kể chuyện nhất, theo đúng định nghĩa của ba số hạng kia,
            // nằm ở đây" — không phụ thuộc vào việc sampler rút ra hình dạng gì.
            //
            // Kiểm chéo (yếu hơn, ghi lại để minh bạch): trung bình nhân của phân bố đo được
            // là 313.35, trung vị là 474.2. Cả ba đều rơi trên cùng một cao nguyên. Lưu ý
            // trung bình nhân là lập luận YẾU: `-|ln(·)|` là chuẩn L1 trong không gian log,
            // mà tâm tối ưu của L1 là TRUNG VỊ chứ không phải trung bình; và phân bố này
            // lưỡng đỉnh rõ (p25 = 54 so với trung vị 447), nên không thống kê tâm nào thật
            // sự có ý nghĩa một mình.
            //
            // ĐO ĐỘ NHẠY, vì ba con số trên lệch nhau tới 51%: chạy lại nguyên vòng search
            // 1000 trial ở cả 313.0, 361.0 và 474.0 cho **cùng một genome thắng**, giống
            // nhau tới từng chữ số của cả 10 chiều. Lựa chọn tâm trong cao nguyên này không
            // đổi kết quả; chỉ đổi thang của J (winner J = 3.714 / 3.856 / 4.128).
            //
            // GIỮ ĐỐI XỨNG có chủ ý. Dữ liệu cho thấy phía DƯỚI target đã bị các số hạng
            // khác phạt sẵn (tổng không-density rơi 3.51 → 1.11 khi ed đi từ 361 xuống 35,
            // chủ yếu qua `temporal_variance`), còn phía TRÊN thì KHÔNG số hạng nào khác
            // phạt (tổng đó phẳng ~3.3 tới tận ed = 2932). Bất đối xứng hoá số hạng này sẽ
            // đếm hai lần phía dưới; sự bất đối xứng cần thiết đã do các số hạng khác cấp.
            //
            // Cảnh báo: hằng này là tính chất của KHÔNG GIAN SEARCH đo được ở `bin/calibrate`,
            // không phải hằng số vật lý. Đổi cận trong `sample_genome` thì phải đo lại. Fix
            // round 1 ĐÃ đo lại sau khi đổi cận hai chiều tiêu tán: phân bố `event_density`
            // ra giống hệt tới từng bit trên cả 1000 trial (hai chiều đó đổi `zone_diversity`
            // và do đó J, nhưng KHÔNG đổi `event_density` ở bất kỳ trial nào).
            target_event_density: 361.0,
        }
    }
}

/// Số hạng temporal của `J` — một CỬA CHẶN (guard), KHÔNG PHẢI một phần thưởng.
///
/// `pub` và tách riêng CÓ CHỦ Ý: `bin/calibrate --probe` phải trừ đúng số hạng này ra khỏi
/// `J` để in cột `nonJ`. Bản Task 9c round 0 để probe tự viết lại công thức, và khi
/// `objective()` đổi dạng thì probe vẫn trừ dạng cũ `3·tanh(tv·2000)` — sai ~0 ở genome
/// thắng nhưng tới ~1,05 ngay trong cụm chết, đúng vùng task này nghiên cứu. Đó là CÙNG một
/// lớp lỗi với điểm neo `1,83e-4` bị trôi: một đại lượng dẫn xuất tham chiếu tới một dạng đã
/// đổi. Một hàm, hai chỗ gọi, không thể lệch nữa.
///
/// # Dạng
///
/// Sigmoid trên thang LOG: ~0 dưới `TEMPORAL_KNEE`, ~`w.temporal` trên đó, chuyển tiếp trong
/// đúng khoảng ranh giới đóng-băng/còn-sống ĐO ĐƯỢC. Dạng log chứ không phải `tanh(k·tv)` vì
/// `tv` khả dĩ trải **3,07 bậc độ lớn** (1,30e-4 … 1,70e-1 trên 6000 quan sát) — một hệ số
/// nhân tuyến tính duy nhất không thể vừa phân giải được đầu dưới vừa không bão hoà đầu
/// trên, và đó chính là cái bẫy đã sập hai lần.
///
/// `tv = 0` đi qua `ln(0) = -inf` → `tanh(-inf) = -1` → trả về đúng `0.0`, không `NaN`.
///
/// # Bão hoà ở MODE TRÊN là cố ý, và số liệu bắt buộc phải thế
///
/// Brief Task 9c yêu cầu gỡ bão hoà để số hạng có gradient ở vùng search thực sự chọn lựa.
/// **Đo đạc BÁC BỎ yêu cầu đó.** Trong mode trên (`tv > 1e-3`, n = 1197 genome), `tv` cao
/// hơn là XẤU HƠN theo đúng những tiêu chí dự án quan tâm: Spearman(tv, het_pass) =
/// **−0,176**, Spearman(tv, het_var) = **−0,246**, Spearman(tv, org_gap) = **−0,139**, còn
/// tổng ba số hạng còn lại của `J` thì phẳng (−0,037).
///
/// Quan hệ thật là **hình chuông ngược**, nên fix round 1 đã thử cả họ hàm HAI PHÍA (đỉnh ở
/// mép trên thung lũng rồi giảm dần) chứ không chỉ họ đơn điệu tăng — xem
/// `test_temporal_term_is_flat_across_the_measured_top_region` và task-9c-report.md fix
/// round 1. Kết luận giữ nguyên bằng số.
///
/// # Số hạng này đang TRƠ — đo được, ghi lại để không ai tưởng nó đang gánh việc
///
/// Bỏ hẳn số hạng ra khỏi `J` KHÔNG đổi genome thắng trên 2000 genome: ba số hạng còn lại đã
/// tách cụm chết khỏi mode trên 1,79 điểm ở chỗ hai bên gần nhau nhất, và genome chết tốt
/// nhất xếp hạng **541/2000**, không có genome chết nào trong top-500. Một phần lý do nằm ở
/// chính `phase_term`: thế giới chết có `phase_entropy = 0` nên đã mất sẵn ~0,87 điểm.
///
/// Giữ lại vì spec §4 R1 là một YÊU CẦU (thế giới đóng băng nhưng đa dạng không gian phải
/// thua), vì giá của nó bằng 0, và vì cận search bị sửa gần như mỗi task. Guard không ràng
/// buộc vẫn là guard.
pub fn temporal_term(temporal_variance: f64, w: &ObjectiveWeights) -> f64 {
    w.temporal
        * 0.5
        * (1.0 + ((temporal_variance.max(0.0) / TEMPORAL_KNEE).ln() / TEMPORAL_LOG_WIDTH).tanh())
}

/// Điểm chất lượng của một quỹ đạo. Cao hơn là tốt hơn.
///
/// Yêu cầu trước (không kiểm tra ở release để giữ hot path rẻ): `q.event_density > -1.0`
/// và `w.target_event_density > -1.0`, nếu không `ratio.ln()` bên dưới cho `ln(0)` hoặc NaN.
/// `measure()` không bao giờ tạo `event_density < 0` và `Default` cho `target_event_density =
/// 361.0`, nên điều kiện này luôn đúng với đường đi hiện có — ghi lại ở đây để BẤT KỲ constructor
/// nào tạo `ObjectiveWeights`/`TrajectoryQuality` thủ công sau này (vd. bin/calibrate.rs) vẫn
/// giữ đúng nó.
pub fn objective(q: &TrajectoryQuality, w: &ObjectiveWeights) -> f64 {
    debug_assert!(
        q.event_density > -1.0 && w.target_event_density > -1.0,
        "event_density ({}) và target_event_density ({}) phải > -1.0 để ratio.ln() không phân kỳ",
        q.event_density,
        w.target_event_density
    );

    // Đa dạng: bão hoà bằng tanh để một zone bùng nổ không thắng cả hàm mục tiêu.
    let diversity_term = w.diversity * (q.zone_diversity * 10.0).tanh();

    // Biến động thời gian — ĐÂY LÀ MỘT CỬA CHẶN (guard), KHÔNG PHẢI MỘT PHẦN THƯỞNG.
    //
    let temporal_term = temporal_term(q.temporal_variance, w);

    // Mật độ sự kiện: phạt hai đầu, dùng sai số tương đối trên thang log
    // để 0 sự kiện và 300 sự kiện đều bị phạt mà không phân kỳ.
    let ratio = (q.event_density + 1.0) / (w.target_event_density + 1.0);
    let density_term = w.event_density * (-ratio.ln().abs());

    let phase_term = w.phase_entropy * q.phase_entropy;

    let penalty = if q.collapsed_to_uniform { w.uniformity_penalty } else { 0.0 };

    diversity_term + temporal_term + density_term + phase_term - penalty
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{WorldConfig, ZoneState, ZoneStateSerial};

    fn ring(n: u32, seed: u64) -> (UniverseState, WorldConfig) {
        let world = WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        };
        let mut s = UniverseState::new(1);
        for i in 0..n {
            let mut z = ZoneState::new(100.0);
            z.structured_mass = 40.0;
            z.population_proxy = 0.4;
            z.update_material_stress();
            s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
        }
        let m = n as usize;
        for i in 0..m {
            s.zones[i].neighbors = vec![((i + m - 1) % m) as u32, ((i + 1) % m) as u32];
        }
        (s, world)
    }

    #[test]
    fn test_measure_is_deterministic() {
        let (mut a, w) = ring(5, 42);
        let (mut b, _) = ring(5, 42);
        let qa = measure(&mut a, &w, 300);
        let qb = measure(&mut b, &w, 300);
        assert_eq!(qa.zone_diversity, qb.zone_diversity);
        assert_eq!(qa.temporal_variance, qb.temporal_variance);
        assert_eq!(qa.event_density, qb.event_density);
        // phase_entropy sums over a CivilizationPhase-keyed map; a HashMap here would let
        // hasher-seeded iteration order flip a low-order bit between runs. BTreeMap fixes it.
        assert_eq!(qa.phase_entropy, qb.phase_entropy);
        // Same argument, same fix, for the CascadePhase-keyed map — and this one accumulates
        // over every tick, so a single reordered add would compound.
        assert_eq!(qa.cascade_phase_entropy, qb.cascade_phase_entropy);
        assert_eq!(qa.cascade_phase_entropy_final, qb.cascade_phase_entropy_final);
    }

    #[test]
    fn test_all_metrics_are_finite_and_bounded() {
        let (mut s, w) = ring(6, 7);
        let q = measure(&mut s, &w, 500);
        assert!(q.zone_diversity.is_finite() && q.zone_diversity >= 0.0);
        assert!(q.temporal_variance.is_finite() && q.temporal_variance >= 0.0);
        assert!(q.event_density.is_finite() && q.event_density >= 0.0);
        assert!((0.0..=1.0).contains(&q.phase_entropy), "phase_entropy = {}", q.phase_entropy);
        assert_eq!(q.final_tick, 500);
    }

    /// Vũ trụ một zone không có đa dạng KHÔNG GIAN — nhưng vẫn có thể có đa dạng thời gian.
    #[test]
    fn test_single_zone_has_zero_spatial_diversity() {
        let (mut s, w) = ring(1, 3);
        let q = measure(&mut s, &w, 200);
        assert_eq!(q.zone_diversity, 0.0);
    }

    /// Chạy đúng 1 tick nên mỗi chuỗi entropy theo zone chỉ có 1 phần tử — `variance` trả
    /// về 0 qua nhánh bảo vệ `len() < 2`, bất kể công thức bên trong đúng hay sai. Test này
    /// CHỈ bắt lỗi lấy mẫu kép (vd. ghi entropy cả trước lẫn sau vòng lặp `measure`, tạo
    /// chuỗi dài 2 phần tử "giả"); nó KHÔNG kiểm chứng tuyên bố R1 (một quỹ đạo đóng băng
    /// qua NHIỀU tick vẫn phải cho temporal_variance ~0) — đó là việc của
    /// `test_evolving_trajectory_has_positive_temporal_variance` bên dưới, đo trên trục
    /// đối lập: quỹ đạo THẬT SỰ tiến triển thì variance phải rõ ràng dương.
    #[test]
    fn test_single_tick_measurement_reports_zero_temporal_variance() {
        let (mut s, w) = ring(4, 9);
        let q = measure(&mut s, &w, 1);
        assert!(
            q.temporal_variance < 1e-12,
            "một tick duy nhất không thể có biến động thời gian: {}",
            q.temporal_variance
        );
    }

    /// R1, vế còn lại: một quỹ đạo THẬT SỰ tiến triển phải cho temporal_variance dương rõ
    /// rệt — không có test này, `temporal_variance` bị hardcode về `0.0` vẫn xanh trên cả
    /// năm test khác trong file này (xác nhận bằng bite-check: xem báo cáo fix-round).
    ///
    /// Sàn chọn từ ĐO ĐẠC, không đoán: quét temporal_variance qua seed × kích thước ring
    /// {4,5,8} tại 2000 tick, cùng fixture `ring()` với các test khác ở đây.
    ///
    /// **Số liệu đã ĐO LẠI ở Task 9c** dưới genome mặc định hiện hành — bản trước ghi
    /// "yếu nhất: seed=9, n=5 → 1.83e-4", đo từ thời Task 7 và giờ SAI: chính `ring(5,9)`
    /// nay cho `1.47e-1`, cao gấp 800 lần, vì genome mặc định đã đổi BA lần kể từ đó. Quét
    /// lại trên n ∈ {4,5,8} × seed ∈ {1,2,3,5,7,9,11,17,42}: yếu nhất là `ring(8,7)` →
    /// `1.81e-4`, tức vẫn gấp ~18 lần sàn `1e-5`. Sàn giữ nguyên để nhất quán với guard
    /// ring-world tương đương ở `heterogeneity.rs`
    /// (`test_zones_are_not_frozen_at_their_equilibrium`).
    ///
    /// Lưu ý điều test này KHÔNG nói: `1.81e-4` không phải "quỹ đạo sống yếu nhất" — đo
    /// bằng ba chỉ số độc lập thì `ring(8,7)` là thế giới CHẾT (`phase_entropy` = 0). Test
    /// này chỉ chặn `temporal_variance` bị hardcode về 0; việc phân loại sống/chết là của
    /// `TEMPORAL_KNEE` và `test_temporal_term_separates_...`.
    #[test]
    fn test_evolving_trajectory_has_positive_temporal_variance() {
        const TEMPORAL_FLOOR: f64 = 1e-5;
        let (mut s, w) = ring(5, 9);
        let q = measure(&mut s, &w, 2000);
        assert!(
            q.temporal_variance > TEMPORAL_FLOOR,
            "quỹ đạo 2000 tick phải có biến động entropy thời gian thật sự, đo được {:.3e}",
            q.temporal_variance
        );
    }

    /// `cascade_phase_shannon_entropy` phải ĐỌC ĐÚNG `cascade_phase`, không phải `phase`.
    ///
    /// Đây là điểm khác biệt duy nhất giữa nó và `phase_shannon_entropy`, nên test đặt hai
    /// trường LỆCH NHAU: mọi zone cùng `CivilizationPhase` (mặc định Tribal) nhưng
    /// `cascade_phase` chia đôi Normal/Collapse. Nếu hàm đọc nhầm trường thì nó trả 0.
    #[test]
    fn test_cascade_phase_entropy_reads_cascade_phase_not_civilization_phase() {
        use crate::types::CascadePhase;
        let (mut s, _) = ring(4, 1);
        for (i, z) in s.zones.iter_mut().enumerate() {
            z.state.cascade_phase = if i % 2 == 0 { CascadePhase::Normal } else { CascadePhase::Collapse };
        }
        // 2 pha đều nhau trên 4 zone: H = ln(2); chuẩn hoá theo ln(4) → đúng 0.5.
        let h = cascade_phase_shannon_entropy(&s);
        assert!((h - 0.5).abs() < 1e-12, "chia đôi Normal/Collapse phải cho 0.5, đo {}", h);
        // Cùng trạng thái đó, phase_shannon_entropy phải là 0 — mọi zone vẫn cùng
        // CivilizationPhase. Nếu hai số bằng nhau thì một trong hai hàm đọc nhầm trường.
        assert_eq!(phase_shannon_entropy(&s), 0.0);
    }

    /// Mọi zone cùng một `CascadePhase` → entropy 0; và giá trị luôn ∈ [0, 1].
    #[test]
    fn test_cascade_phase_entropy_is_zero_when_uniform_and_bounded() {
        let (mut s, w) = ring(6, 13);
        assert_eq!(
            cascade_phase_shannon_entropy(&s),
            0.0,
            "trạng thái khởi tạo mọi zone đều Normal nên entropy phải là 0"
        );
        let q = measure(&mut s, &w, 400);
        assert!(
            (0.0..=1.0).contains(&q.cascade_phase_entropy),
            "cascade_phase_entropy = {}",
            q.cascade_phase_entropy
        );
        assert!(
            (0.0..=1.0).contains(&q.cascade_phase_entropy_final),
            "cascade_phase_entropy_final = {}",
            q.cascade_phase_entropy_final
        );
    }

    /// Entropy Shannon = 0 khi mọi zone cùng một pha.
    #[test]
    fn test_phase_entropy_is_zero_when_all_zones_share_a_phase() {
        let (mut s, w) = ring(5, 11);
        // Chỉ 20 tick — chưa zone nào vượt ngưỡng structured_mass > 50 để rời Tribal.
        let q = measure(&mut s, &w, 20);
        assert_eq!(q.phase_entropy, 0.0, "mọi zone đang ở Tribal nên entropy phải là 0");
    }

    fn q(diversity: f64, temporal: f64, events: f64, phase: f64, collapsed: bool) -> TrajectoryQuality {
        qc(diversity, temporal, events, phase, 0.0, collapsed)
    }

    /// Cùng `q()` nhưng đặt được `cascade_phase_entropy` — dùng cho các test của số hạng mới.
    fn qc(
        diversity: f64,
        temporal: f64,
        events: f64,
        phase: f64,
        cascade_phase: f64,
        collapsed: bool,
    ) -> TrajectoryQuality {
        TrajectoryQuality {
            zone_diversity: diversity,
            temporal_variance: temporal,
            event_density: events,
            phase_entropy: phase,
            cascade_phase_entropy: cascade_phase,
            cascade_phase_entropy_final: cascade_phase,
            collapsed_to_uniform: collapsed,
            final_tick: 2000,
        }
    }

    #[test]
    fn test_more_diversity_scores_higher() {
        let w = ObjectiveWeights::default();
        assert!(
            objective(&q(0.10, 0.01, 20.0, 0.5, false), &w)
                > objective(&q(0.01, 0.01, 20.0, 0.5, false), &w)
        );
    }

    /// Hai neo ĐO ĐƯỢC của ranh giới đóng-băng/còn-sống, dưới genome mặc định hiện hành.
    ///
    /// Phân loại bằng ba chỉ số KHÔNG PHẢI `temporal_variance` — chênh entropy giữa các zone,
    /// `phase_entropy`, |Δentropy| mỗi tick — nên đây không phải là lấy phân vị của chính đại
    /// lượng đang hiệu chuẩn rồi gọi nó là ranh giới. Bảng quét đầy đủ ở doc của
    /// `TEMPORAL_KNEE`.
    const MEASURED_FROZEN_CEILING: f64 = 1.901_569e-4;
    const MEASURED_LIVING_FLOOR: f64 = 9.954_947e-4;

    /// R1: hai thế giới cùng đa dạng không gian, thế giới CÒN BIẾN ĐỘNG phải thắng.
    ///
    /// # Mốc "sống" cũ là một thế giới CHẾT, và đó là lý do số hạng này hỏng hai lần
    ///
    /// Bản trước dùng `1.83e-4` làm "quỹ đạo sống yếu nhất đo được", trích từ `ring(5, 9)`
    /// ở Task 7. Task 9c đo lại: (a) chính fixture đó giờ cho `1.47e-1`, cao gấp **800 lần**,
    /// vì genome mặc định đã đổi BA lần kể từ đó; (b) mọi fixture còn cho biên độ `~1.8e-4`
    /// dưới genome hiện hành là thế giới CHẾT — `phase_entropy` đúng bằng 0 sau 2000 tick,
    /// chênh entropy không gian ≤ 0,047, |Δentropy|/tick ~1e-3. Nói cách khác test này từng
    /// khẳng định "một thế giới chết phải thắng một thế giới chết hơn, cách biệt > 0,3", và
    /// nó XANH — vì thang 2000 được hiệu chỉnh riêng để làm đúng điều đó.
    ///
    /// Bản này dùng SÀN SỐNG đo được (`9.954947e-4`, `ring(4,42)`: chênh entropy không gian
    /// 0,411, `phase_entropy` 0,314) so với quỹ đạo đóng băng tổng hợp `1.67e-28` (task
    /// trước, chế độ entropy-saturation). Ngưỡng 0,3 GIỮ NGUYÊN — chỉ số đo đầu vào được sửa,
    /// không phải tiêu chí.
    #[test]
    fn test_a_living_world_beats_a_frozen_one_at_equal_spatial_diversity() {
        let w = ObjectiveWeights::default();
        let frozen = objective(&q(0.10, 1.67e-28, 20.0, 0.5, false), &w);
        let living = objective(&q(0.10, MEASURED_LIVING_FLOOR, 20.0, 0.5, false), &w);
        assert!(
            living > frozen,
            "hàm mục tiêu không phân biệt được thế giới sống với thế giới đóng băng: {} vs {}",
            living,
            frozen
        );
        assert!(
            living - frozen > 0.3,
            "thế giới sống thắng nhưng biên quá mỏng để có ý nghĩa trong search: {} vs {}",
            living,
            frozen
        );
    }

    /// Số hạng temporal phải TÁCH được trần-chết đo được khỏi sàn-sống đo được.
    ///
    /// Điều kiện dựng lại từ hai NEO ĐO ĐƯỢC chứ không đọc `TEMPORAL_KNEE` /
    /// `TEMPORAL_LOG_WIDTH` — chỉnh hằng nào ra khỏi cửa sổ thì test này đỏ. Đây là cái mà
    /// hai lần hỏng trước KHÔNG có: một khẳng định ràng thang vào ranh giới thật, thay vì
    /// vào một điểm tham chiếu có thể trôi đi mà không ai biết.
    ///
    /// Ngưỡng `0.15` / `2.85` = trong vòng 5% của hai đầu biên độ 3,0 — chính là tiêu chí đã
    /// dùng để suy ra `TEMPORAL_LOG_WIDTH`, phát biểu lại ở dạng kết quả quan sát được.
    #[test]
    fn test_temporal_term_separates_the_measured_frozen_ceiling_from_the_measured_living_floor() {
        let w = ObjectiveWeights::default();
        // Cô lập số hạng: mọi đầu vào khác giữ nguyên, chỉ đổi temporal_variance.
        let term = |tv: f64| {
            objective(&q(0.05, tv, w.target_event_density, 0.5, false), &w)
                - objective(&q(0.05, 0.0, w.target_event_density, 0.5, false), &w)
        };

        let frozen = term(MEASURED_FROZEN_CEILING);
        let living = term(MEASURED_LIVING_FLOOR);
        assert!(
            frozen <= 0.15,
            "thế giới ĐÓNG BĂNG mạnh nhất đo được (tv = {:.6e}) vẫn ăn {:.4} điểm temporal — \
             thang đang thưởng cho việc đứng yên",
            MEASURED_FROZEN_CEILING,
            frozen
        );
        assert!(
            living >= 2.85,
            "thế giới SỐNG yếu nhất đo được (tv = {:.6e}) chỉ nhận {:.4}/{} điểm temporal — \
             thang đang phạt nhầm một thế giới còn biến động",
            MEASURED_LIVING_FLOOR,
            living,
            w.temporal
        );
        // Và quỹ đạo đóng băng tổng hợp phải về đúng 0, không phải "gần 0".
        assert!(
            term(1.67e-28) < 1e-9,
            "quỹ đạo đóng băng tổng hợp vẫn nhận {:.3e} điểm temporal",
            term(1.67e-28)
        );
    }

    /// Số hạng temporal PHẢI bão hoà trên cụm sống — đây là quyết định, không phải sơ suất.
    ///
    /// Brief Task 9c yêu cầu ngược lại (gỡ bão hoà để có gradient ở vùng top). Đo trên 1197
    /// genome trong mode trên bác bỏ yêu cầu đó: `tv` cao hơn tương quan ÂM với mọi tiêu chí
    /// dự án quan tâm (Spearman −0,176 với het_pass, −0,246 với het_var, −0,139 với org_gap)
    /// và phẳng với phần còn lại của `J` (−0,037). Hai dạng ĐƠN ĐIỆU TĂNG duy nhất có
    /// gradient thật ở đó chọn genome tệ hơn (het_pass 0/10 so với 3/10).
    ///
    /// # Đã thử cả họ HAI PHÍA, không chỉ họ đơn điệu — fix round 1
    ///
    /// Quan hệ thật là hình chuông ngược (het_pass theo nửa-bậc `tv`: 0,000 / 0,037 / 0,216 /
    /// **0,716** / 0,302 / 0,254 / 0,079, đỉnh ở `tv ≈ 3,2e-3`), nên "đơn điệu tăng là sai"
    /// KHÔNG tự động suy ra "phẳng ở trên là đúng". Round 0 chỉ so 12 dạng đơn điệu — thiếu.
    ///
    /// Fix round 1 thêm 12 dạng hai phía: chuông log-Gauss (đỉnh 2,2e-3 / 7,1e-3 / 2,2e-2 /
    /// 5e-2, độ rộng 1,0–2,5), cao nguyên có trần (`4,35e-4 … 7e-3 / 3e-2 / 7e-2`), và
    /// log-L1 hai phía ĐÚNG dạng của số hạng density (`−c·|ln(tv/đỉnh)|`). **Không dạng nào
    /// chọn genome tốt hơn**: chúng cho het_pass 0/10, 1/10 hoặc 2/10, so với 3/10 của dạng
    /// đang dùng. Kể cả trường hợp ĐỐI KHÁNG — chuông đặt đỉnh ĐÚNG tại `tv` của genome có
    /// het_pass cao nhất toàn bộ (5/10, `tv = 0,052649`), quét độ rộng 0,05–1,5 — vẫn không
    /// bao giờ chọn được nó, vì ở độ rộng đủ hẹp để vượt khoảng cách nonJ 0,3819 thì một
    /// genome KHÁC lại được đẩy lên trước.
    ///
    /// Test này ĐỎ nếu ai đó hạ thang để "sửa" bão hoà — và thông điệp lỗi chỉ thẳng vào số
    /// đo, để lần thứ ba không xảy ra. Dải `[0.0228, 0.1446]` là `temporal_variance` của
    /// top-50 genome theo `J` trên 2000 genome đã probe.
    #[test]
    fn test_temporal_term_is_flat_across_the_measured_top_region() {
        const TOP_REGION_MIN: f64 = 0.0228;
        const TOP_REGION_MAX: f64 = 0.1446;
        let w = ObjectiveWeights::default();
        let term = |tv: f64| {
            objective(&q(0.05, tv, w.target_event_density, 0.5, false), &w)
                - objective(&q(0.05, 0.0, w.target_event_density, 0.5, false), &w)
        };
        let lo = term(TOP_REGION_MIN);
        let hi = term(TOP_REGION_MAX);
        assert!(
            (hi - lo).abs() < 1e-6,
            "số hạng temporal biến thiên {:.3e} trên vùng top đo được [{}, {}] — nó đang xếp \
             hạng giữa các thế giới SỐNG, mà ở đó tương quan đo được với het_pass/het_var/\
             org_gap đều ÂM. Xem doc của temporal_term trước khi hạ thang.",
            hi - lo,
            TOP_REGION_MIN,
            TOP_REGION_MAX
        );
        assert!(lo > 2.99, "vùng top phải ăn gần trọn số hạng, đo {}", lo);
    }

    /// `objective() − temporal_term()` phải KHÔNG còn phụ thuộc `temporal_variance`.
    ///
    /// Đây là tính chất mà cột `nonJ` của `bin/calibrate --probe` dựa vào, và nó chỉ đúng nếu
    /// `objective()` dùng ĐÚNG `temporal_term()` chứ không phải một bản chép. Round 0 để probe
    /// chép công thức; `objective()` đổi dạng, probe thì không, và cột `nonJ` lệch tới 1,1577
    /// ngay trong cụm chết (ở genome thắng chỉ 3,5e-10, nên không lộ ra ở đâu cả).
    ///
    /// Test này đỏ nếu (a) ai đó chép lại công thức ở đâu đó rồi hai bản trôi khỏi nhau, hoặc
    /// (b) `objective()` mọc thêm một số hạng phụ thuộc `temporal_variance` mà `temporal_term`
    /// không biết — lúc đó `nonJ` lại thành một đại lượng không có nghĩa.
    #[test]
    fn test_removing_the_temporal_term_removes_all_temporal_dependence() {
        let w = ObjectiveWeights::default();
        let base = objective(&q(0.05, 0.0, 400.0, 0.5, false), &w)
            - temporal_term(0.0, &w);
        for tv in [1e-30, 1e-6, 1.9e-4, 4.35e-4, 1e-3, 0.05, 0.17, 1.0, 1e6] {
            let non_j = objective(&q(0.05, tv, 400.0, 0.5, false), &w) - temporal_term(tv, &w);
            assert!(
                (non_j - base).abs() < 1e-12,
                "nonJ phụ thuộc temporal_variance: tại tv = {} cho {} thay vì {}",
                tv,
                non_j,
                base
            );
        }
    }

    /// Hai NEO phải còn nằm hai bên gối, ĐO LẠI, dưới `KernelGenome::default()` hiện hành.
    ///
    /// # Đây là vòng khoá mà Task 7 để hở
    ///
    /// `TEMPORAL_KNEE` là một hằng theo đơn vị `tv`, suy ra từ hai fixture đo dưới genome mặc
    /// định **tại thời điểm hiệu chuẩn**. Ánh xạ `tv` ↔ sống/chết KHÔNG bất biến theo genome:
    /// genome Task 9 cho `tv = 0.000271` với `phase_entropy = 0.3138` trên cùng fixture 8
    /// zone — sống, mà nằm dưới gối. Nên nếu genome mặc định đổi và hai neo trôi, gối thành
    /// vô nghĩa **mà mọi test khác vẫn xanh**, vì chúng đều hardcode neo.
    ///
    /// Đó chính xác là chuyện đã xảy ra với `1.83e-4`: nó đúng ở Task 7, genome đổi ba lần
    /// (Task 9, Task 9b round 0, Task 9b fix round 1), và không gì đỏ. Test này ĐO thay vì
    /// hardcode, nên lần sau sẽ đỏ.
    ///
    /// Khẳng định ba việc cho mỗi neo: nó vẫn ở đúng phía gối, `phase_entropy` của nó vẫn ở
    /// đúng phía (0 so với > 0), và giá trị `tv` đo được vẫn khớp hằng đã ghi trong doc.
    #[test]
    fn test_the_measured_anchors_still_straddle_the_knee_under_the_default_genome() {
        // Trần chết: ring(5, 7). Sàn sống: ring(4, 42). Cùng fixture `ring()` mà cả module
        // này dùng, `measure()` với đúng 2000 tick như lúc hiệu chuẩn.
        let (mut frozen_state, fw) = ring(5, 7);
        let frozen = measure(&mut frozen_state, &fw, 2000);
        let (mut living_state, lw) = ring(4, 42);
        let living = measure(&mut living_state, &lw, 2000);

        assert_eq!(
            frozen.phase_entropy, 0.0,
            "neo TRẦN CHẾT ring(5,7) không còn chết: phase_entropy = {} (tv = {:.6e}) — \
             genome mặc định đã trôi khỏi lúc hiệu chuẩn TEMPORAL_KNEE, phải đo lại cả hai neo",
            frozen.phase_entropy, frozen.temporal_variance
        );
        assert!(
            living.phase_entropy > 0.0,
            "neo SÀN SỐNG ring(4,42) không còn sống: phase_entropy = {} (tv = {:.6e})",
            living.phase_entropy,
            living.temporal_variance
        );
        assert!(
            frozen.temporal_variance < TEMPORAL_KNEE,
            "neo trần chết ring(5,7) trôi lên trên gối: tv = {:.6e} >= {:.6e}",
            frozen.temporal_variance,
            TEMPORAL_KNEE
        );
        assert!(
            living.temporal_variance > TEMPORAL_KNEE,
            "neo sàn sống ring(4,42) trôi xuống dưới gối: tv = {:.6e} <= {:.6e}",
            living.temporal_variance,
            TEMPORAL_KNEE
        );
        // Và giá trị đo được phải còn khớp con số đã ghi trong doc của TEMPORAL_KNEE —
        // gối là trung bình nhân của đúng hai số này, nên chúng trôi thì gối sai theo.
        assert!(
            (frozen.temporal_variance - MEASURED_FROZEN_CEILING).abs() < 1e-9,
            "ring(5,7) đo {:.9e}, doc ghi {:.9e}",
            frozen.temporal_variance,
            MEASURED_FROZEN_CEILING
        );
        assert!(
            (living.temporal_variance - MEASURED_LIVING_FLOOR).abs() < 1e-9,
            "ring(4,42) đo {:.9e}, doc ghi {:.9e}",
            living.temporal_variance,
            MEASURED_LIVING_FLOOR
        );
    }

    /// Đơn điệu không giảm, hữu hạn, và bằng ĐÚNG 0 tại `tv = 0`.
    ///
    /// `tv = 0` đi qua `ln(0) = -inf` → `tanh(-inf) = -1` → số hạng 0. Nhánh này không có
    /// test nào khác chạm tới và nó là nhánh dễ thành `NaN` nhất nếu ai đó đổi công thức.
    #[test]
    fn test_temporal_term_is_monotone_finite_and_zero_at_zero() {
        let w = ObjectiveWeights::default();
        let term = |tv: f64| {
            objective(&q(0.05, tv, w.target_event_density, 0.5, false), &w)
                - objective(&q(0.05, 0.0, w.target_event_density, 0.5, false), &w)
        };
        assert_eq!(term(0.0), 0.0, "tv = 0 phải cho đúng 0, không phải NaN");
        let mut prev = f64::NEG_INFINITY;
        let mut tv = 1e-8;
        while tv < 1.0 {
            let v = term(tv);
            assert!(v.is_finite(), "số hạng không hữu hạn tại tv = {}", tv);
            assert!(v >= prev - 1e-12, "số hạng giảm tại tv = {}: {} < {}", tv, v, prev);
            prev = v;
            tv *= 1.2;
        }
    }

    /// Mật độ sự kiện bị phạt hai đầu: quá ít và quá nhiều đều tệ hơn mục tiêu.
    ///
    /// Dùng BIÊN ĐỘ ĐO ĐƯỢC chứ không phải số tượng trưng, theo bài học Task 7. Bản trước
    /// dùng `too_few = 0.0` và `too_many = 300.0`; Task 9b Bước 1 đo trên 2000 genome và
    /// thấy `event_density` khả dĩ nằm trong `[31.0, 3881.0]` — nên `0.0` là một đầu vào hệ
    /// KHÔNG BAO GIỜ sinh ra, và `300.0` nằm gần như đúng ở target mới. Nói cách khác test cũ
    /// chứng minh tính hai đầu ở một chế độ hư cấu, giống hệt cách test `temporal` của Task 7
    /// chứng minh số hạng đó "cắn" ở biên độ gấp 100–200 lần thực tế. Ở đây dùng đúng cực
    /// tiểu và cực đại đo được.
    #[test]
    fn test_event_density_is_penalised_on_both_sides() {
        const MEASURED_MIN: f64 = 31.0;
        const MEASURED_MAX: f64 = 3881.0;
        let w = ObjectiveWeights::default();
        let at_target = objective(&q(0.05, 0.01, w.target_event_density, 0.5, false), &w);
        let too_few = objective(&q(0.05, 0.01, MEASURED_MIN, 0.5, false), &w);
        let too_many = objective(&q(0.05, 0.01, MEASURED_MAX, 0.5, false), &w);
        assert!(at_target > too_few, "quá ít sự kiện phải bị phạt: {} vs {}", at_target, too_few);
        assert!(at_target > too_many, "quá nhiều sự kiện phải bị phạt: {} vs {}", at_target, too_many);
    }

    /// Target phải nằm TRONG dải `event_density` mà hệ thật sự sinh ra.
    ///
    /// Đây là bite-check đứng riêng cho việc đổi hằng: nó ĐỎ nếu ai đó quay
    /// `target_event_density` về 20.0 (hoặc bất cứ giá trị nào ngoài dải đo được), vì lúc đó
    /// "phạt hai đầu" lại thành đơn điệu trên toàn miền khả dĩ — chính khiếm khuyết Task 9b
    /// sửa. Test trên (`..._penalised_on_both_sides`) KHÔNG bắt được điều đó: với
    /// `target = 20.0` nó vẫn XANH một cách rỗng, vì cả `31.0` lẫn `3881.0` đều nằm cùng
    /// một phía của 20.0 nên cả hai đều bị phạt nặng hơn điểm `ed = 20.0` — mà `ed = 20.0`
    /// là một trạng thái hệ không bao giờ đạt tới. Cần cả hai test.
    ///
    /// Dải `[31.0, 3881.0]` đo ở Task 9b Bước 1: 2 search seed độc lập × 1000 trial, cả hai
    /// cho cùng cực tiểu 31.0 (cực đại 3881.0 / 3777.0 — lấy cái lớn hơn).
    #[test]
    fn test_target_event_density_lies_inside_the_measured_range() {
        const MEASURED_MIN: f64 = 31.0;
        const MEASURED_MAX: f64 = 3881.0;
        let w = ObjectiveWeights::default();
        assert!(
            w.target_event_density > MEASURED_MIN && w.target_event_density < MEASURED_MAX,
            "target_event_density = {} nằm NGOÀI dải khả dĩ đo được [{}, {}] — phạt hai đầu \
             trở thành phạt một đầu trên toàn không gian search",
            w.target_event_density,
            MEASURED_MIN,
            MEASURED_MAX
        );
        // Và phải đủ xa hai biên để cả hai nhánh thật sự có gradient: ít nhất 1 nửa đơn vị
        // log tới mỗi biên (đo được: ln(314/32) = 2.28, ln(3882/314) = 2.51).
        let to_low = ((w.target_event_density + 1.0) / (MEASURED_MIN + 1.0)).ln();
        let to_high = ((MEASURED_MAX + 1.0) / (w.target_event_density + 1.0)).ln();
        assert!(
            to_low > 0.5 && to_high > 0.5,
            "target quá sát một biên: log-khoảng cách xuống {:.3}, lên {:.3}",
            to_low,
            to_high
        );
    }

    #[test]
    fn test_uniform_collapse_is_heavily_penalised() {
        let w = ObjectiveWeights::default();
        let ok = objective(&q(0.05, 0.01, 20.0, 0.5, false), &w);
        let collapsed = objective(&q(0.05, 0.01, 20.0, 0.5, true), &w);
        assert!(collapsed < ok - 0.5, "hội tụ đồng nhất chưa bị phạt đủ nặng");
    }

    #[test]
    fn test_objective_is_finite_for_extreme_inputs() {
        let w = ObjectiveWeights::default();
        for v in [
            objective(&q(0.0, 0.0, 0.0, 0.0, true), &w),
            objective(&q(1e6, 1e6, 1e6, 1.0, false), &w),
        ] {
            assert!(v.is_finite(), "J = {} không hữu hạn", v);
        }
    }
}
