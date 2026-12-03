//! Các bước quanh tick mà PHP chạy trong `AutonomicPulseAction`.
//!
//! Openspec `engine-authority-model` xếp toán mô phỏng (entropy, diffusion, rule VM)
//! là việc của kernel Rust. Regulator, scheduler và EvolutionarySpark không nằm trong
//! PhaseRegistry OVERLAP: chúng chọn vũ trụ, sửa axiom của world, và ghi fact.
//! Vì vậy chúng ở orchestrator, trước và sau `Advance`, không được nhét vào `worldos-core`.
//!
//! Psychology, SocialGraph và Institutions không có công thức tick độc lập. PHP gọi chúng
//! qua listener của sự kiện advance. Kernel đã tính trạng thái; orchestrator không mô phỏng lại.

use serde_json::{json, Map, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct Regulation {
    pub axioms: Map<String, Value>,
    pub paradox: f64,
    pub chronicle: Option<String>,
}

pub fn regulate(axioms: &Value, entropy: f64, tech: f64, stability: f64, population: f64) -> Regulation {
    let current = axioms.as_object().cloned().unwrap_or_default();
    let mut next = Map::new();
    let rate = num(current.get("entropy_rate"), 1.0);
    if entropy > 0.8 && rate > 0.5 {
        next.insert("entropy_rate".into(), json!((rate * 0.9).max(0.4)));
    }
    let ceiling = num(current.get("tech_ceiling"), 1.0);
    if tech < 0.2 && ceiling < 1.2 {
        next.insert("tech_ceiling".into(), json!((ceiling * 1.1).min(1.3)));
    }
    let growth = num(current.get("growth_multiplier"), 1.0);
    if population < 50.0 && growth < 2.0 {
        next.insert("growth_multiplier".into(), json!(growth * 1.5));
    }
    let order = num(current.get("order_bias"), 0.0);
    if stability < 0.3 && order < 0.5 {
        next.insert("order_bias".into(), json!(order + 0.1));
    }
    let mut paradox = 0.0;
    for (key, value) in &next {
        paradox += (num(Some(value), 0.0) - num(current.get(key), 1.0)).abs();
    }
    let chronicle = if next.is_empty() {
        None
    } else if paradox > 0.3 {
        Some("THIÊN ĐẠO NGHỊCH LÝ: Cưỡng ép thay đổi các hằng số quá mức đã gây ra phản chấn. Entropy bùng nổ!".into())
    } else {
        Some("Lồng quay của thực tại xoay chuyển. Thiên Đạo vừa điều chỉnh lại các hằng số hằng hữu.".into())
    };
    Regulation { axioms: next, paradox, chronicle }
}

pub fn priority(entropy: f64, zones: usize, settlements: usize, fields: [f64; 5]) -> f64 {
    let complexity = (zones as f64 / 12.0).clamp(0.0, 1.0);
    let civilization = (settlements as f64 / 8.0).clamp(0.0, 1.0);
    let entropy_score = (1.0 - entropy).clamp(0.0, 1.0);
    let novelty = (fields.iter().map(|field| (field - 0.5).powi(2)).sum::<f64>() / 5.0).sqrt().clamp(0.0, 1.0);
    let mut score = novelty * 0.25 + complexity * 0.30 + civilization * 0.25 + entropy_score * 0.20;
    if (0.7..0.9).contains(&entropy) {
        score += 0.1;
    }
    (score.clamp(0.0, 1.0) * 10_000.0).round() / 10_000.0
}

pub fn spark_text(entropy: f64, stability: f64, seed: i64, tick: i64) -> Option<(&'static str, &'static str)> {
    if !(entropy < 0.2 && stability > 0.8) {
        return None;
    }
    let mut rng = SparkRng::new(seed, tick, 999);
    let category = if rng.next_float() < 0.5 { "DISCOVERY" } else { "RELIGION" };
    let lines: &[&str] = if category == "DISCOVERY" {
        &[
            "Một tia sáng ý thức bùng lên: Lửa đã được thuần hóa.",
            "Sự tò mò dẫn lối: Một công cụ mới từ đá đã thành hình.",
            "Quan sát bầu trời: Sự khởi đầu của tri thức về thời gian.",
        ]
    } else {
        &[
            "Một giấc mơ kỳ lạ: Lời thì thầm của đấng sáng tạo.",
            "Vẻ đẹp của tự nhiên được sùng bái: Ngôi đền đầu tiên được dựng lên.",
            "Cảm nhận về sự vô hạn: Một hệ thống niềm tin sơ khai được hình thành.",
        ]
    };
    let index = (rng.next_float() * lines.len() as f64) as usize;
    Some((category, lines[index.min(lines.len() - 1)]))
}

/// Cùng thuật toán `SimulationRng` của PHP: crc32 rồi SplitMix, mask 53 bit.
pub struct SparkRng {
    state: i64,
}

impl SparkRng {
    pub fn new(seed: i64, tick: i64, actor: i64) -> Self {
        let label = format!("{seed}:{tick}:{actor}");
        let mixed = i64::from(crc32(label.as_bytes())) | 0xDEAD_BEEF;
        Self { state: mixed }
    }

    pub fn next_float(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15u64 as i64);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9u64 as i64);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EBu64 as i64);
        z ^= z >> 31;
        (z & 0x1F_FFFF_FFFF_FFFF) as f64 / 9_007_199_254_740_992.0
    }
}

pub fn resolve_archetype(tech_level: i64, entropy: f64, stability: f64, draw: f64) -> String {
    let mut pool = vec![
        ("Người Thường", 1.5),
        ("Người Sản Xuất", 1.0),
        ("Thương Nhân", 0.4),
        ("Học Giả", 0.2),
        ("Hành Giả", 0.1),
        ("Chiến Binh", 0.3),
    ];
    if tech_level >= 3 {
        pool.push(("Kỹ Sư", 0.2));
    }
    if stability > 0.6 {
        pool.push(("Hộ Vệ", 0.15));
        pool.push(("Lãnh Đạo", 0.05));
    }
    pool.push(("Tu Sĩ", 0.15));
    pool.push(("Tín Đồ", 0.15));
    if entropy > 0.6 {
        pool.push(("Kẻ Phá Bĩnh", 0.1));
    }
    if entropy > 0.7 {
        scale(&mut pool, "Chiến Binh", 2.0);
    } else if entropy < 0.3 {
        scale(&mut pool, "Học Giả", 1.5);
        scale(&mut pool, "Thương Nhân", 1.5);
    }
    if stability < 0.4 {
        scale(&mut pool, "Lãnh Đạo", 2.0);
    }
    let total: f64 = pool.iter().map(|(_, weight)| weight).sum();
    let mut cursor = 0.0;
    let target = draw.clamp(0.0, 0.999_999) * total;
    for (name, weight) in &pool {
        cursor += weight;
        if target <= cursor {
            return (*name).to_string();
        }
    }
    pool[0].0.to_string()
}

fn scale(pool: &mut [(&str, f64)], name: &str, factor: f64) {
    if let Some(item) = pool.iter_mut().find(|item| item.0 == name) {
        item.1 *= factor;
    }
}

fn num(value: Option<&Value>, default: f64) -> f64 {
    value.and_then(Value::as_f64).or_else(|| value.and_then(Value::as_i64).map(|item| item as f64)).unwrap_or(default)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn regulator_matches_the_php_thresholds() {
        let result = regulate(&json!({"entropy_rate": 1.0, "tech_ceiling": 1.0, "growth_multiplier": 1.0, "order_bias": 0.0}), 0.9, 0.1, 0.2, 40.0);
        assert!((num(result.axioms.get("entropy_rate"), 0.0) - 0.9).abs() < 1e-9);
        assert!((num(result.axioms.get("tech_ceiling"), 0.0) - 1.1).abs() < 1e-9);
        assert!((num(result.axioms.get("growth_multiplier"), 0.0) - 1.5).abs() < 1e-9);
        assert!((result.paradox - 0.8).abs() < 1e-9);
        assert!(result.chronicle.unwrap().contains("NGHỊCH LÝ"));
    }

    #[test]
    fn scheduler_matches_the_dsl_weights() {
        let score = priority(0.8, 6, 4, [0.5, 0.5, 0.5, 0.5, 0.5]);
        assert!((score - 0.415).abs() < 1e-9);
    }

    #[test]
    fn spark_rng_matches_php_crc32_splitmix() {
        let mut rng = SparkRng::new(7, 3, 999);
        let draw = rng.next_float();
        assert!((draw - 0.06006731953740052).abs() < 1e-12);
        let spark = spark_text(0.1, 0.9, 7, 3).unwrap();
        assert_eq!(spark.0, "DISCOVERY");
    }

    #[test]
    fn calm_world_prefers_the_common_archetype() {
        assert_eq!(resolve_archetype(1, 0.2, 0.9, 0.0), "Người Thường");
    }
}
