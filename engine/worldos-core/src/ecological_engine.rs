use crate::types::{ZoneState, Biome, CascadePhase};

/// Engine for Phase 2: Ecological Collapse & Phase Transitions
pub struct EcologicalEngine {
    pub instability_threshold: f64,
}

impl EcologicalEngine {
    pub fn new(instability_threshold: f64) -> Self {
        Self { instability_threshold }
    }

    /// Update ecological state of a zone.
    /// Returns an optional event description if a transition or collapse occurs.
    pub fn update(&self, zone: &mut ZoneState) -> Option<String> {
        // 1. Biome-specific growth/decay
        match zone.biome {
            Biome::Forest => {
                // Forests grow steadily but are sensitive to entropy
                zone.eco_fields.biomass = (zone.eco_fields.biomass + 0.01 * (1.0 - zone.entropy)).min(1.0);
                zone.eco_fields.biodiversity = (zone.eco_fields.biodiversity + 0.005 * (1.0 - zone.material_stress)).min(1.0);
            }
            Biome::Steppe => {
                zone.eco_fields.biomass = (zone.eco_fields.biomass + 0.005).min(0.6);
                zone.eco_fields.biodiversity = (zone.eco_fields.biodiversity + 0.003).min(0.4);
            }
            Biome::Tundra => {
                zone.eco_fields.biomass = (zone.eco_fields.biomass + 0.001).min(0.3);
                zone.eco_fields.biodiversity = (zone.eco_fields.biodiversity + 0.001).min(0.2);
            }
            Biome::Desert => {
                zone.eco_fields.biomass = (zone.eco_fields.biomass - 0.001).max(0.0);
                zone.eco_fields.biodiversity = (zone.eco_fields.biodiversity - 0.001).max(0.0);
            }
            _ => {}
        }

        // 2. Resource Stress Calculation (Doc V6 §4.1 variant)
        // High population + Low biodiversity = High stress
        let pop_pressure = (zone.population_proxy * 1.5).min(1.0);
        zone.eco_fields.resource_stress = (pop_pressure * 0.4 + (1.0 - zone.eco_fields.biodiversity) * 0.4 + zone.entropy * 0.2).clamp(0.0, 1.0);

        // 3. Ecological Phase Transition
        //
        // Ngưỡng chuyển biome phải bám vào tham số cấu hình của engine, không hard-code.
        // Trước đây `instability_threshold` chỉ chi phối nhánh sụp đổ, nên đặt nó lên
        // 0.99 vẫn không ngăn được Forest → Steppe.
        //
        // Dùng `max` chứ không phải `min`: engine bất ổn định hơn (threshold cao hơn)
        // phải làm chuyển biome KHÓ hơn. Với `instability_threshold = 0.7` — giá trị
        // local_update.rs dùng — cả hai ngưỡng rơi về đúng hằng số cũ (0.8 và 0.9),
        // nên hành vi ở đường chạy thật không đổi.
        let forest_shift_threshold = self.instability_threshold.max(0.8);
        let desert_shift_threshold = self.instability_threshold.max(0.9);

        if zone.biome == Biome::Forest
            && zone.eco_fields.resource_stress > forest_shift_threshold
            && zone.eco_fields.biomass < 0.3
        {
            zone.biome = Biome::Steppe;
            zone.eco_fields.biodiversity *= 0.5;
            return Some("Ecological Transition: Forest to Steppe".to_string());
        }

        if zone.biome == Biome::Steppe && zone.eco_fields.resource_stress > desert_shift_threshold {
            zone.biome = Biome::Desert;
            zone.eco_fields.biomass *= 0.2;
            return Some("Ecological Transition: Steppe to Desert".to_string());
        }

        // 4. Ecological Collapse Trigger
        //
        // Vùng đã cạn sinh khối thì không còn gì để "sụp đổ" — phát sự kiện ở đây chỉ
        // tạo nhiễu cho tầng tường thuật.
        const MIN_BIOMASS_TO_COLLAPSE: f64 = 0.01;
        if zone.eco_fields.resource_stress > self.instability_threshold
            && zone.eco_fields.biomass > MIN_BIOMASS_TO_COLLAPSE
            && zone.cascade_phase != CascadePhase::Collapse
        {
            // Check for sudden collapse
            if zone.entropy > 0.7 || zone.material_stress > 0.7 {
                zone.cascade_phase = CascadePhase::Collapse;
                zone.trauma = (zone.trauma + 0.3).min(1.0);
                zone.eco_fields.biodiversity *= 0.3;
                return Some("Ecological Collapse Triggered!".to_string());
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::EcologicalFields;

    fn stressed_forest_zone() -> ZoneState {
        let mut zone = ZoneState::new(100.0);
        zone.biome = Biome::Forest;
        zone.eco_fields = EcologicalFields {
            biomass: 0.2,
            biodiversity: 0.1,
            resource_stress: 0.9,
        };
        zone.population_proxy = 1.0;
        zone.entropy = 0.5;
        zone
    }

    fn healthy_forest_zone() -> ZoneState {
        let mut zone = ZoneState::new(100.0);
        zone.biome = Biome::Forest;
        zone.eco_fields = EcologicalFields {
            biomass: 0.9,
            biodiversity: 0.8,
            resource_stress: 0.1,
        };
        zone.population_proxy = 0.3;
        zone.entropy = 0.05;
        zone
    }

    #[test]
    fn test_biome_shift() {
        let mut zone = stressed_forest_zone();
        let engine = EcologicalEngine::new(0.7);
        let event = engine.update(&mut zone);

        assert_eq!(zone.biome, Biome::Steppe);
        assert!(event.is_some());
        assert!(event.unwrap().contains("Steppe"));
    }

    #[test]
    fn test_healthy_forest_stays_forest() {
        let mut zone = healthy_forest_zone();
        let engine = EcologicalEngine::new(0.7);
        let event = engine.update(&mut zone);

        assert_eq!(zone.biome, Biome::Forest, "healthy forest should not shift");
        assert!(event.is_none(), "no event expected for stable biome");
    }

    #[test]
    fn test_tundra_under_extreme_stress_collapses_without_biome_shift() {
        let mut zone = ZoneState::new(100.0);
        zone.biome = Biome::Tundra;
        zone.eco_fields = EcologicalFields {
            biomass: 0.05,
            biodiversity: 0.02,
            resource_stress: 0.95, // overwritten by update(); not read before being recomputed
        };
        zone.population_proxy = 0.8;
        zone.entropy = 0.8;

        let engine = EcologicalEngine::new(0.3); // lower threshold
        let event = engine.update(&mut zone);

        // Derivation (see ecological_engine.rs `update`):
        // 1. Tundra branch: biomass = (0.05 + 0.001).min(0.3) = 0.051
        //                   biodiversity = (0.02 + 0.001).min(0.2) = 0.021
        // 2. resource_stress recomputed: pop_pressure = min(0.8*1.5, 1.0) = 1.0
        //    resource_stress = 1.0*0.4 + (1.0 - 0.021)*0.4 + 0.8*0.2 = 0.9516
        // 3. No Forest/Steppe transition rule matches Tundra, so biome is untouched.
        // 4. Collapse trigger: 0.9516 > threshold(0.3) and cascade_phase != Collapse,
        //    and entropy(0.8) > 0.7, so collapse fires: cascade_phase -> Collapse,
        //    trauma = (0.0 + 0.3).min(1.0) = 0.3, biodiversity *= 0.3 -> 0.021 * 0.3 = 0.0063.
        assert_eq!(zone.biome, Biome::Tundra, "no transition rule targets Tundra");
        assert_eq!(
            event.as_deref(),
            Some("Ecological Collapse Triggered!"),
            "extreme entropy under a low instability threshold must trigger collapse"
        );
        assert_eq!(zone.cascade_phase, CascadePhase::Collapse);
        assert!((zone.trauma - 0.3).abs() < 1e-6, "trauma should gain 0.3, got {}", zone.trauma);
        assert!(
            (zone.eco_fields.biodiversity - 0.0063).abs() < 1e-6,
            "biodiversity should be cut to 30% post-collapse, got {}",
            zone.eco_fields.biodiversity
        );
        assert!(
            (zone.eco_fields.resource_stress - 0.9516).abs() < 1e-6,
            "resource_stress should be recomputed from biodiversity/population/entropy, got {}",
            zone.eco_fields.resource_stress
        );
    }

    #[test]
    fn test_desert_with_no_biomass_stays_desert() {
        let mut zone = ZoneState::new(100.0);
        zone.biome = Biome::Desert;
        zone.eco_fields = EcologicalFields {
            biomass: 0.0,
            biodiversity: 0.0,
            resource_stress: 1.0,
        };
        zone.population_proxy = 0.0;
        zone.entropy = 0.9;

        let engine = EcologicalEngine::new(0.5);
        let event = engine.update(&mut zone);

        // Desert should not transition away since no biomass to support another biome.
        assert!(event.is_none(), "dead desert should not shift");
    }

    #[test]
    fn test_engine_threshold_prevents_early_shift() {
        let mut zone = stressed_forest_zone();
        // Very high threshold — even a stressed forest won't trigger shift.
        let engine = EcologicalEngine::new(0.99);
        let event = engine.update(&mut zone);

        assert_eq!(zone.biome, Biome::Forest);
        assert!(event.is_none());
    }
}
