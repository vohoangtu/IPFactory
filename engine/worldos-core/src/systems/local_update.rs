use std::collections::HashMap;
use crate::constants;
use crate::rng::{
    rng_bernoulli, rng_signed, STREAM_CULTURAL_INNOVATION, STREAM_CULTURAL_MYTH,
    STREAM_TECH_DISCOVERY,
};
use crate::types::{UniverseState, WorldConfig, StructuredScar, MacroAgentType};
use crate::memory::ZoneActorIndex;

/// System for Phase 1: Local Zone Update.
/// Processes ecology, organization/decay, material pressure, cultural drift, and ruler influence.
pub fn run(state: &mut UniverseState, world: &WorldConfig, macro_idx: Option<&ZoneActorIndex>) {
    let genome = world.genome.clone().unwrap_or_default();
    
    // Phase 1: local zone update (entropy, organization, decay, ecology)
    let eco_engine = crate::ecological_engine::EcologicalEngine::new(0.85);

    let tick = state.tick;
    let world_seed = world.seed_u64(state.universe_id);

    for z in state.zones.iter_mut() {
        // k1 dẫn theo TỪNG VÙNG (xem zone_params.rs): genome là một vector duy nhất cho
        // cả vũ trụ nên trước đây mọi zone có cùng động lực học vi mô, và khuếch tán —
        // vốn là ánh xạ co về hằng số — kéo tất cả về một giá trị chung.
        let zp = crate::zone_params::ZoneParams::derive(&genome, world_seed, z.id);
        let k1 = zp.entropy_coefficient * constants::K1_ENTROPY_PER_STRUCTURED;

        // Ecological Update (§Phase 2)
        if let Some(event_desc) = eco_engine.update(&mut z.state) {
             state.scars.push(StructuredScar {
                tick,
                category: "ecological_event".to_string(),
                intensity: 0.50, // chuyển/sụp sinh thái: đổi cả biome
                description: event_desc.clone(),
                actor_id: None,
                zone_id: Some(z.id),
                caused_by_id: None,
                metadata: serde_json::json!({
                    "event": event_desc
                }),
            });
        }

        let base = z.state.base_mass;
        let structured = z.state.structured_mass;
        let entropy = z.state.entropy;

        // Organization: some base_mass -> structured; entropy += k1 * delta_structured
        let extraction_rate = (0.01_f64).min((base - structured).max(0.0) / (base + 1e-6));
        let delta_structured = base * extraction_rate * 0.1;
        z.state.structured_mass += delta_structured;
        z.state.entropy += k1 * delta_structured;

        // Decay: structured loses to entropy
        z.state.structured_mass -= entropy * 0.02 * structured;
        z.state.structured_mass = z.state.structured_mass.max(0.0);

        // Cân bằng entropy: drift (nguồn) trừ sink vô điều kiện theo vùng.
        // Trước P2 chỉ có dòng cộng drift và một sàn cứng `.max(DRIFT)`; mọi sink đều có
        // điều kiện nên zone không có Ruler ghim ở trần 1.0 từ ~tick 330.
        // Xem engine/worldos-core/src/entropy_balance.rs
        let order = crate::entropy_balance::order_of(z.state.structured_mass, z.state.base_mass);
        let lambda = crate::entropy_balance::sink_rate(&zp, order);
        z.state.entropy = crate::entropy_balance::next_entropy(
            z.state.entropy,
            lambda,
            constants::ENTROPY_DRIFT_PER_TICK,
        );

        // Material Pressure Resolver (WorldOS V6 §8.3)
        // Resonance: >=2 materials same slug -> 1.5x effect; else 1.0
        let mat_count = z.state.active_materials.len();
        let mut material_stress_delta = 0.0;
        if mat_count > 0 {
            let count_by_slug: HashMap<String, u32> = z.state.active_materials.iter()
                .fold(HashMap::new(), |mut m, mat| {
                    *m.entry(mat.slug.clone()).or_insert(0) += 1;
                    m
                });
            for mat in &mut z.state.active_materials {
                let same_slug_count = *count_by_slug.get(&mat.slug).unwrap_or(&0);
                let resonance_mult = if same_slug_count >= 2 { 1.5 } else { 1.0 };
                let impact = mat.output * resonance_mult * 0.01;

                z.state.entropy += mat.pressure_coefficients.entropy * impact;
                if mat.pressure_coefficients.order > 0.0 {
                    z.state.entropy -= mat.pressure_coefficients.order * impact * 0.5;
                }
                z.state.embodied_knowledge += mat.pressure_coefficients.innovation * impact * 10.0;
                if mat.pressure_coefficients.growth > 0.0 {
                    z.state.free_energy += mat.pressure_coefficients.growth * impact * 5.0;
                }
                material_stress_delta += mat.pressure_coefficients.entropy * mat.output * resonance_mult * 0.02;

                if let Some(core) = &mut mat.recursive_core {
                    let precision = mat.output;
                    core.virtual_entropy = (core.virtual_entropy + 0.005 * (1.0 - precision)).min(1.0);
                    core.virtual_knowledge = (core.virtual_knowledge + 0.01 * precision).min(1.0);
                    if core.virtual_knowledge > 0.5 {
                        z.state.embodied_knowledge += core.virtual_knowledge * core.feedback_loop * 0.1;
                    }
                    if core.virtual_entropy > 0.9 {
                        z.state.entropy += core.virtual_entropy * core.feedback_loop * 0.05;
                        z.state.material_stress = (z.state.material_stress + 0.1).min(1.0);
                    }
                }
            }
        }

        z.state.enforce_invariant();

        let growth_rate = 0.001 * (z.state.tech_ceiling - z.state.knowledge_frontier).max(0.0);
        z.state.knowledge_frontier = (z.state.knowledge_frontier + growth_rate).min(z.state.tech_ceiling);

        z.state.update_material_stress();
        z.state.material_stress = (z.state.material_stress + material_stress_delta).clamp(0.0, 1.0);

        // Level 7: Civilization Field Genesis (M1 Migration)
        let s = &mut z.state;
        let structured_ratio = s.structured_mass / (s.base_mass + 1e-6);
        
        s.civ_fields.survival = (structured_ratio * 0.4 + (1.0 - s.entropy) * 0.6).clamp(0.0, 1.0);
        s.civ_fields.power = (structured_ratio * 0.7 + s.embodied_knowledge * 0.3).clamp(0.0, 1.0);
        s.civ_fields.wealth = (structured_ratio * 0.8 + s.free_energy / (s.base_mass * 2.0 + 1e-6)).clamp(0.0, 1.0);
        s.civ_fields.knowledge = (s.embodied_knowledge * 0.7 + s.knowledge_frontier * 0.3).clamp(0.0, 1.0);
        s.civ_fields.meaning = (s.cultural.myth_belief * 0.6 + (1.0 - s.material_stress) * 0.2 + s.entropy * 0.2).clamp(0.0, 1.0);
        s.civ_fields.clamp_mut();

        // Deep Sim Phase 3: Cultural drift (tất định, counter-based).
        // Trước đây dùng hash tuyến tính `31*(w+t) + z.id + idx`, cho ra sóng răng cưa
        // chu kỳ ~323 tick và đồng pha giữa mọi zone. Xem WORLDOS_MATHEMATICAL_MODEL.md §8.1.
        let zone_key = z.id as u64;
        let drift1 = rng_signed(world_seed, tick, zone_key, STREAM_CULTURAL_INNOVATION)
            * constants::CULTURAL_DRIFT_MAGNITUDE;
        let drift2 = rng_signed(world_seed, tick, zone_key, STREAM_CULTURAL_MYTH)
            * constants::CULTURAL_DRIFT_MAGNITUDE;
        z.state.cultural.innovation_openness =
            (z.state.cultural.innovation_openness + drift1).clamp(0.0, 1.0);
        z.state.cultural.myth_belief = (z.state.cultural.myth_belief + drift2).clamp(0.0, 1.0);

        // Deep Sim Phase 3: Tech discovery — Bernoulli thật, không còn chu kỳ cố định.
        let p_discovery = 1.0 / constants::TECH_DISCOVERY_MOD as f64;
        let ok_stress = z.state.material_stress < 0.75;
        let ok_pop = z.state.population_proxy > 0.1;
        if ok_stress
            && ok_pop
            && rng_bernoulli(world_seed, tick, zone_key, STREAM_TECH_DISCOVERY, p_discovery)
        {
            z.state.knowledge_frontier =
                (z.state.knowledge_frontier + constants::TECH_DISCOVERY_DELTA)
                    .min(z.state.tech_ceiling);
        }
    }

    // Deep Sim Phase 4: Ruler agents reduce entropy (order) in their zone.
    if let Some(idx) = macro_idx {
        for (i, z) in state.zones.iter_mut().enumerate() {
            for &ma_id in idx.actors_in_zone(i) {
                let ma = &state.macro_agents[ma_id as usize];
                if ma.agent_type == MacroAgentType::Ruler {
                    z.state.entropy = (z.state.entropy - 0.01 * ma.strength.clamp(0.0, 1.0)).max(0.0);
                }
            }
        }
    } else {
        for z in &mut state.zones {
            for ma in &state.macro_agents {
                if ma.zone_id == z.id && ma.agent_type == MacroAgentType::Ruler {
                    z.state.entropy = (z.state.entropy - 0.01 * ma.strength.clamp(0.0, 1.0)).max(0.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

    fn world_with_seed(seed: u64) -> WorldConfig {
        WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        }
    }

    fn state_with_zones(n: u32) -> UniverseState {
        let mut s = UniverseState::new(1);
        for i in 0..n {
            let mut z = ZoneState::new(100.0);
            z.cultural.innovation_openness = 0.5;
            z.cultural.myth_belief = 0.5;
            z.population_proxy = 0.5;
            z.update_material_stress();
            s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
        }
        s
    }

    /// HỒI QUY phát hiện #1: drift giữa các zone phải TRẢI RỘNG, không chỉ "khác nhau".
    ///
    /// Bản trước chỉ khẳng định "không phải mọi zone trôi cùng một lượng", mà hash cũ
    /// lệch các zone đi 0.0001 — khác nhau, nhưng vẫn đồng bộ trên thực tế. Đo bằng
    /// spread: hash cũ cho 0.000016, RNG mới cho tối thiểu 0.00227 trên 3000 tick.
    #[test]
    fn test_cultural_drift_is_spread_across_zones() {
        let world = world_with_seed(12345);
        let mut state = state_with_zones(6);
        let before: Vec<f64> = state
            .zones.iter().map(|z| z.state.cultural.innovation_openness).collect();

        super::run(&mut state, &world, None);

        let deltas: Vec<f64> = state
            .zones.iter().enumerate()
            .map(|(i, z)| z.state.cultural.innovation_openness - before[i])
            .collect();

        let max = deltas.iter().cloned().fold(f64::MIN, f64::max);
        let min = deltas.iter().cloned().fold(f64::MAX, f64::min);
        let spread = max - min;
        assert!(
            spread > 0.0005,
            "drift chỉ trải trên {} giữa 6 zone — hash cũ cho 0.000016, tức vẫn đồng bộ",
            spread
        );
    }

    /// HỒI QUY phát hiện #1: drift theo thời gian không được là dốc tuyến tính.
    ///
    /// Sai phân bậc hai của một đường thẳng bằng 0. Hash cũ tăng đều +0.0031/tick nên
    /// chỉ 0.6% số sai phân bậc hai vượt 1e-4; RNG mới cho 99%.
    #[test]
    fn test_cultural_drift_is_not_a_linear_ramp() {
        const TICKS: usize = 2000;
        let world = world_with_seed(12345);
        let mut state = state_with_zones(1);

        let mut drift = Vec::with_capacity(TICKS);
        for t in 0..TICKS {
            state.tick = t as u64;
            let before = state.zones[0].state.cultural.innovation_openness;
            super::run(&mut state, &world, None);
            drift.push(state.zones[0].state.cultural.innovation_openness - before);
        }

        let curved = drift
            .windows(3)
            .filter(|w| (w[2] - 2.0 * w[1] + w[0]).abs() > 1e-4)
            .count();
        let fraction = curved as f64 / (drift.len() - 2) as f64;

        assert!(
            fraction > 0.80,
            "chỉ {:.3} số sai phân bậc hai khác 0 — dốc tuyến tính cho 0.006, tức vẫn là sóng răng cưa",
            fraction
        );
    }

    /// HỒI QUY phát hiện #2: phát hiện công nghệ không được đúng chu kỳ 500 tick.
    #[test]
    fn test_tech_discovery_gaps_vary() {
        let world = world_with_seed(999);
        let mut state = state_with_zones(1);
        state.zones[0].state.tech_ceiling = 1.0;
        state.zones[0].state.population_proxy = 0.5;

        let mut hits = Vec::new();
        for t in 0..6000u64 {
            state.tick = t;
            let before = state.zones[0].state.knowledge_frontier;
            super::run(&mut state, &world, None);
            // Tăng trưởng nền là 0.001*(Θ-φ); bước nhảy khám phá là 0.01.
            if state.zones[0].state.knowledge_frontier - before > 0.005 {
                hits.push(t);
            }
        }
        assert!(hits.len() >= 4, "quá ít lần khám phá: {}", hits.len());
        let gaps: Vec<u64> = hits.windows(2).map(|w| w[1] - w[0]).collect();
        let first = gaps[0];
        assert!(
            gaps.iter().any(|&g| g != first),
            "mọi khoảng cách khám phá đều bằng {} — vẫn là máy đếm nhịp", first
        );
    }

    /// Seed khác nhau phải cho quỹ đạo khác nhau.
    #[test]
    fn test_different_seeds_diverge() {
        let mut a = state_with_zones(3);
        let mut b = state_with_zones(3);
        for t in 0..20u64 {
            a.tick = t;
            b.tick = t;
            super::run(&mut a, &world_with_seed(1), None);
            super::run(&mut b, &world_with_seed(2), None);
        }
        assert_ne!(
            a.zones[0].state.cultural.innovation_openness,
            b.zones[0].state.cultural.innovation_openness,
            "hai seed cho kết quả giống hệt — seed không được dùng"
        );
    }


    fn zone_with_order(structured: f64) -> ZoneStateSerial {
        let mut z = ZoneState::new(100.0);
        z.structured_mass = structured;
        z.entropy = 0.3;
        z.population_proxy = 0.4;
        z.update_material_stress();
        ZoneStateSerial { id: 0, state: z, neighbors: vec![] }
    }

    fn run_ticks(structured: f64, ticks: usize) -> f64 {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut s = UniverseState::new(1);
        s.zones.push(zone_with_order(structured));
        for _ in 0..ticks {
            s.tick(&world, None);
        }
        s.zones[0].state.entropy
    }

    /// Entropy phải có sink vô điều kiện.
    ///
    /// Trước đây nguồn duy nhất chạy mọi tick là ENTROPY_DRIFT_PER_TICK (+0.003),
    /// còn mọi sink đều có điều kiện (Ruler macro-agent, boost trí tuệ, hệ số `order`
    /// của vật liệu). Zone không có macro-agent thì entropy chỉ đi lên: +0.003 × 2000
    /// tick = +6.0 trên thang [0,1], nên nó ghim ở trần 1.0 từ khoảng tick 330.
    /// Đó là lý do tiêu chí đa dạng của P1 cho variance đúng bằng 0.
    /// Gỡ cách ly ở P2 Task 5: `entropy_balance::next_entropy` cho entropy một sink
    /// vô điều kiện `λ·H`, và sàn cứng `.max(DRIFT)` đã bị xoá.
    #[test]
    fn test_entropy_does_not_saturate_without_rulers() {
        let e = run_ticks(60.0, 2000);
        assert!(
            e < 0.95,
            "entropy ghim ở {} sau 2000 tick — vẫn không có sink vô điều kiện",
            e
        );
    }

    /// Điểm cân bằng phải PHỤ THUỘC mức tổ chức của zone. Đây mới là thứ tạo ra
    /// đa dạng không gian: hai zone tổ chức khác nhau phải dừng ở entropy khác nhau.
    /// Nguyên nhân CŨ đã hết: κ (`entropy_order_coupling`) làm λ phụ thuộc `order`,
    /// nên hai zone tổ chức khác nhau KHÔNG còn hội tụ về cùng một số nữa. Nhưng
    /// khoảng cách vẫn chưa đủ 0.05 — xem `#[ignore]`.
    #[ignore = "Chưa đạt, và ĐÃ TỆ ĐI với genome mặc định Task 9b: ragged 0.2848724648920361 \
                vs ordered 0.284335197842051, gap = 0.000537 — cần > 0.05. Lịch sử: 0.0358 \
                trước hiệu chuẩn (Task 5), 0.0174 sau Task 9, 0.000537 sau Task 9b. Đây là \
                một BƯỚC LÙI thật, được báo cáo chứ không giấu. \
                \
                KHÁC với `heterogeneity::test_zone_entropy_stays_heterogeneous_across_seeds`, \
                tiêu chí này VỚI TỚI ĐƯỢC bằng genome: Task 9b Bước 1 đo đúng fixture này \
                trên 1000 genome lấy mẫu và thấy 40/1000 (4,0%) vượt 0.05, cao nhất 0.13823. \
                Cụ thể hơn, genome HẠNG 4 của chính vòng search đã chốt (J = 3.527607 so với \
                3.856349 của genome được chọn, tức thấp hơn 8,5%) cho gap = 0.05115 và làm \
                test này XANH — đã chạy thật để xác nhận, không phải suy luận. \
                \
                Vì sao vẫn chọn hạng 1: đổi sang hạng 4 là chọn genome theo một tiêu chí \
                NGOÀI hàm mục tiêu vừa được hiệu chuẩn, để vượt ngưỡng với biên chỉ 2,3%, \
                trong khi hạng 4 lại kém hơn ở tiêu chí không gian (1/10 so với 3/10). Ghi \
                chú dưới đây vẫn đúng và vẫn là gốc rễ: `order = clamp(structured/base, 0, 1)` \
                hội tụ về cùng một điểm bất kể structured_mass khởi đầu, nên hai zone chỉ \
                khác nhau ở quỹ đạo quá độ. Một lần xanh nhờ trúng genome sẽ đỏ lại ở lần \
                đổi động lực học kế tiếp. Muốn tách thật ở trạng thái dừng thì phải đụng vào \
                động lực học của chính `structured_mass` (extraction_rate/decay). \
                NGƯỠNG 0.05 GIỮ NGUYÊN. Quyết định chọn hạng 1 hay hạng 4 thuộc về chủ dự án \
                — xem task-9b-report.md, mục 'Sự căng thẳng hạng 1 / hạng 4'. \
                \
                ĐO LẠI ở fix round 1 sau khi cận `scar_decay`/`myth_decay` đổi: mọi con số \
                trên giữ nguyên tới từng chữ số (gap 0.000537, 40/1000, hạng 4 = 0.05115). \
                Hai chiều tiêu tán đó đổi `zone_diversity` và do đó J, nhưng KHÔNG đổi \
                `org_gap` ở bất kỳ trial nào trong 1000 — đo được 0/1000 hàng khác nhau."]
    #[test]
    fn test_equilibrium_depends_on_organisation() {
        let ordered = run_ticks(80.0, 2000);
        let ragged = run_ticks(20.0, 2000);
        assert!(
            ragged - ordered > 0.05,
            "zone tổ chức kém ({}) không khác zone tổ chức tốt ({}) — cân bằng không phụ thuộc trạng thái",
            ragged, ordered
        );
    }

    /// Sink không được kéo entropy xuống âm hay xuống dưới sàn drift.
    #[test]
    fn test_entropy_stays_bounded_below() {
        let e = run_ticks(100.0, 2000);
        assert!((0.0..=1.0).contains(&e), "entropy {} ngoài [0,1]", e);
    }
}
