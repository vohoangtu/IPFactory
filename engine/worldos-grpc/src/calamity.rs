use crate::worldos::simulation::EmergentCalamity;
use worldos_core::rng::{
    rng_bernoulli, STREAM_CALAMITY_ECO, STREAM_CALAMITY_PANDEMIC, STREAM_CALAMITY_TECH,
    STREAM_CALAMITY_WAR,
};

pub struct CalamityEngine {
    pub pandemic_threshold: f32,
    pub war_threshold: f32,
    pub ecological_collapse_threshold: f32,
    pub base_trigger_chance: f64,
}

impl CalamityEngine {
    pub fn new() -> Self {
        Self {
            pandemic_threshold: 0.8,
            war_threshold: 0.9,
            ecological_collapse_threshold: 0.85,
            base_trigger_chance: 0.05,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn assess_risks(
        &self,
        world_seed: u64,
        tick: u64,
        global_entropy: f32,
        max_urban_density: f32,
        max_extraction_rate: f32,
        min_cohesion: f32,
        peak_tech_level: f32,
    ) -> Vec<EmergentCalamity> {
        let mut calamities = Vec::new();

        // Avoid triggering calamites too often (e.g., only check every 100 ticks)
        if tick % 100 != 0 {
            return calamities;
        }

        let density_risk = max_urban_density * (1.0 + global_entropy * 0.5);
        let war_risk = (1.0 - min_cohesion) * (1.0 + peak_tech_level);
        let eco_risk = max_extraction_rate * (1.0 + global_entropy);

        if density_risk > self.pandemic_threshold
            && rng_bernoulli(world_seed, tick, 0, STREAM_CALAMITY_PANDEMIC, self.base_trigger_chance)
        {
            calamities.push(EmergentCalamity {
                r#type: "PANDEMIC".to_string(),
                epicenter_zone_id: 1, // Simplified for now
                intensity: 0.8,
                description: "A deadly plague born from overcrowding and high entropy sweeps the lands.".to_string(),
                trigger_tick: tick,
            });
        }

        if war_risk > self.war_threshold
            && rng_bernoulli(world_seed, tick, 0, STREAM_CALAMITY_WAR, self.base_trigger_chance)
        {
            calamities.push(EmergentCalamity {
                r#type: "TOTAL_WAR".to_string(),
                epicenter_zone_id: 1,
                intensity: 0.9,
                description: "Irreconcilable differences and advanced weaponry spark a devastating global conflict.".to_string(),
                trigger_tick: tick,
            });
        }

        if eco_risk > self.ecological_collapse_threshold
            && rng_bernoulli(world_seed, tick, 0, STREAM_CALAMITY_ECO, self.base_trigger_chance)
        {
            calamities.push(EmergentCalamity {
                r#type: "ECOLOGICAL_COLLAPSE".to_string(),
                epicenter_zone_id: 1,
                intensity: 0.85,
                description: "Relentless resource extraction leads to a catastrophic failure of the biosphere.".to_string(),
                trigger_tick: tick,
            });
        }

        // The ultimate filter
        if global_entropy > 0.95
            && peak_tech_level > 0.9
            && rng_bernoulli(world_seed, tick, 0, STREAM_CALAMITY_TECH, self.base_trigger_chance * 2.0)
        {
            calamities.push(EmergentCalamity {
                r#type: "SYSTEM_OVERLOAD".to_string(),
                epicenter_zone_id: 0,
                intensity: 1.0,
                description: "The singularity breaches the containment. Reality itself splinters under the weight of computation.".to_string(),
                trigger_tick: tick,
            });
        }

        calamities
    }

    /// Calculate the devastating impact on actors surviving the calamity
    pub fn calculate_trauma_and_hunger_deltas(&self, active_calamities: &[EmergentCalamity]) -> (f32, f32) {
        let mut trauma_delta = 0.0;
        let mut hunger_delta = 0.0;

        for c in active_calamities {
            match c.r#type.as_str() {
                "PANDEMIC" => {
                    trauma_delta += 0.3 * c.intensity;
                    hunger_delta += 0.1 * c.intensity;
                }
                "TOTAL_WAR" => {
                    trauma_delta += 0.5 * c.intensity;
                    hunger_delta += 0.3 * c.intensity;
                }
                "ECOLOGICAL_COLLAPSE" => {
                    trauma_delta += 0.2 * c.intensity;
                    hunger_delta += 0.5 * c.intensity;
                }
                "SYSTEM_OVERLOAD" => {
                    trauma_delta += 0.8 * c.intensity;
                    hunger_delta += 0.8 * c.intensity;
                }
                _ => {}
            }
        }

        (trauma_delta.clamp(0.0, 1.0), hunger_delta.clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Đầu vào đẩy cả 4 loại rủi ro vượt ngưỡng (bao gồm cả bộ lọc SYSTEM_OVERLOAD)
    /// tại tick=100 (bội số của 100, nếu không assess_risks trả về rỗng ngay).
    /// Không đổi ngưỡng — chỉ chọn input đủ cao để cổng luôn mở, phần còn lại do
    /// rng_bernoulli(base_trigger_chance) quyết định có nổ hay không.
    fn maxed_risk_inputs() -> (f32, f32, f32, f32, f32) {
        // (global_entropy, max_urban_density, max_extraction_rate, min_cohesion, peak_tech_level)
        (1.0, 1.0, 1.0, 0.0, 1.0)
    }

    /// seed=2 cho đúng 1 thảm hoạ (PANDEMIC) — xác nhận bằng khảo sát 200 seed
    /// (47/200 ~ 23.5% seed cho ít nhất 1 thảm hoạ với input này), không phải suy đoán.
    #[test]
    fn test_assess_risks_is_reproducible() {
        let engine = CalamityEngine::new();
        let (entropy, density, extraction, cohesion, tech) = maxed_risk_inputs();
        let a = engine.assess_risks(2, 100, entropy, density, extraction, cohesion, tech);
        let b = engine.assess_risks(2, 100, entropy, density, extraction, cohesion, tech);
        assert!(!a.is_empty(), "seed=2 không sinh thảm hoạ nào — fixture không còn hợp lệ, test sẽ vô nghĩa");
        assert_eq!(a, b, "cùng seed nhưng calamities khác nhau");
    }

    /// seed=2 → PANDEMIC, seed=8 → TOTAL_WAR (cả hai đều nổ đúng 1 thảm hoạ, nhưng khác
    /// loại) — xác nhận qua khảo sát 200 seed ở trên, không suy đoán.
    #[test]
    fn test_assess_risks_depends_on_seed() {
        let engine = CalamityEngine::new();
        let (entropy, density, extraction, cohesion, tech) = maxed_risk_inputs();
        let a = engine.assess_risks(2, 100, entropy, density, extraction, cohesion, tech);
        let b = engine.assess_risks(8, 100, entropy, density, extraction, cohesion, tech);
        assert!(!a.is_empty() && !b.is_empty(), "một trong hai seed không sinh thảm hoạ — fixture không còn hợp lệ");
        assert_ne!(a, b, "đổi seed không đổi calamities — seed chưa được dùng");
    }
}
