use crate::types::{UniverseState, WorldConfig, EmotionField};

/// System for processing layered behavior pipeline.
/// Covers Macro (Emotions), Social (Beliefs, Power, Culture), Meso (Crowds), and Micro (Behavior Graph) layers.
pub fn run(state: &mut UniverseState, world: &WorldConfig) {
    // Ensure behavior_context has enough zones
    if state.behavior_context.emotion_fields.len() < state.zones.len() {
        state.behavior_context.emotion_fields.resize(state.zones.len(), EmotionField::default());
    }

    // 0. LAYERED BEHAVIOR PIPELINE (Phase 3 Architecture)
    
    // A. Macro Layer: Update Emotion Fields (Diffusion/Decay)
    let emotion_engine = crate::emotion_field::EmotionFieldEngine::new(0.01);
    emotion_engine.update(&mut state.behavior_context, &state.actor_table);

    // Bơm xung cảm xúc từ trạng thái zone. Không có nguồn thì trường chỉ có decay
    // và về 0 sau ~100 tick — xem WORLDOS_MATHEMATICAL_MODEL.md §4.3.
    // Biên độ xung cân với decay_rate 0.01 để trạng thái ổn định nằm trong [0, 1]:
    // cân bằng = gain*signal/decay = 0.8*signal với gain 0.008, signal ∈ [0,1].
    // (Plan ghi 0.012, tính theo giả định decay nhân sẵn có — nhưng engine dùng phép
    // trừ, và 0.012 với decay 0.01 cho cân bằng 1.2*signal, vượt 1 khi signal > 0.83.)
    {
        let UniverseState { zones, behavior_context, .. } = state;
        for (idx, z) in zones.iter().enumerate() {
            let s = &z.state;
            let impulse = EmotionField {
                fear: ((s.material_stress * 0.5 + s.trauma * 0.3 + s.entropy * 0.2) * 0.008) as f32,
                anger: ((s.inequality * 0.5 + s.cultural.violence_tolerance * 0.5) * 0.008) as f32,
                hope: ((s.knowledge_frontier * 0.5 + (1.0 - s.entropy) * 0.5) * 0.008) as f32,
                trust: ((s.cultural.collective_trust * 0.7
                    + s.cultural.institutional_respect * 0.3)
                    * 0.008) as f32,
            };
            emotion_engine.add_impulse(behavior_context, idx, impulse);
        }
    }

    // B. Social/Cognitive Layer: Update Beliefs and Power structures
    let belief_engine = crate::social_layers::BeliefSystemEngine::new(0.05);
    belief_engine.update(&mut state.actor_table, &mut state.behavior_context);

    let power_engine = crate::social_layers::PowerStructureEngine::new(0.1);
    power_engine.apply_coercion(&mut state.actor_table, &state.behavior_context);

    let culture_engine = crate::culture_engine::CultureEngine::new(0.02);
    culture_engine.update(&mut state.actor_table, &state.behavior_context, &state.zones);

    // C. Meso Layer: Cluster Crowds and Apply Crowd Dynamics
    let mut mass_engine = crate::mass_behavior::MassBehaviorEngine::new();
    mass_engine.detect_crowds(&state.actor_table, &state.behavior_context);
    mass_engine.apply_dynamics(&mut state.actor_table, &state.behavior_context);

    // D. Micro Layer: Evaluate Behavior Graph (Data-Driven)
    let nodes = world.behavior_graph.clone().unwrap_or_default();
    let mut micro_engine = crate::behavior_graph::BehaviorGraphEngine::new(nodes); 
    micro_engine.evaluate(&mut state.actor_table, &state.behavior_context);
}

#[cfg(test)]
mod tests {
    use crate::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

    fn fearful_universe() -> UniverseState {
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.material_stress = 0.9;
        z.trauma = 0.8;
        z.entropy = 0.7;
        z.cultural.collective_trust = 0.2;
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        s
    }

    /// HỒI QUY phát hiện #7: trường cảm xúc không được teo về 0.
    #[test]
    fn test_emotion_field_does_not_decay_to_zero() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut s = fearful_universe();
        for _ in 0..300 {
            super::run(&mut s, &world);
        }
        let f = &s.behavior_context.emotion_fields[0];
        assert!(f.fear > 0.01, "fear teo về {}", f.fear);
    }

    /// Zone yên bình phải có sợ hãi thấp — nguồn phải phụ thuộc trạng thái.
    #[test]
    fn test_calm_zone_has_low_fear() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.cultural.collective_trust = 0.9;
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        for _ in 0..300 {
            super::run(&mut s, &world);
        }
        assert!(
            s.behavior_context.emotion_fields[0].fear < 0.2,
            "zone yên bình có fear = {}", s.behavior_context.emotion_fields[0].fear
        );
    }

    /// Cảm xúc bị chặn trong [0, 1].
    #[test]
    fn test_emotion_fields_stay_bounded() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut s = fearful_universe();
        for _ in 0..1000 {
            super::run(&mut s, &world);
        }
        let f = &s.behavior_context.emotion_fields[0];
        for (name, v) in [("fear", f.fear), ("anger", f.anger), ("hope", f.hope), ("trust", f.trust)] {
            assert!((0.0..=1.0).contains(&v), "{} = {} ngoài [0,1]", name, v);
        }
    }
}
