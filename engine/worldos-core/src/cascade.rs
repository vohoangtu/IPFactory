//! Event-driven cascade: when Pressure > COLLAPSE_THRESHOLD, emit event and cascade Famine → Riots → Collapse.

use crate::constants;
use crate::rng::{rng, rng_bernoulli, rng_unit, STREAM_BLACK_SWAN, STREAM_CASCADE_HAZARD, STREAM_COSMOGENESIS};
use crate::types::{CascadePhase, WorldConfig, UniverseState};
use serde::{Serialize, Deserialize};

fn phase_name(p: CascadePhase) -> &'static str {
    match p {
        CascadePhase::Normal => "Normal",
        CascadePhase::Famine => "Famine",
        CascadePhase::Riots => "Riots",
        CascadePhase::Collapse => "Collapse",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SimEvent {
    Crisis,
    Famine,
    Riots,
    Collapse,
    RegimeShift,
    MicroMode,
    MetaCycle,
    DeityIntervention,
    WavefunctionCollapse,
    Cosmogenesis, // Phase 61: Spontaneous generation of a child universe (§V9)
    // Doc 21 §8: Black Swan / Rare Event (deterministic hash(seed, tick))
    BlackSwanMeteor,
    BlackSwanPlague,
    BlackSwanProphet,
}

/// Process one tick: run 3-phase tick, then check pressure and optionally cascade.
/// Returns events emitted this tick (for logging / Laravel).
pub fn tick_with_cascade(
    state: &mut UniverseState,
    world: &WorldConfig,
    max_cascade: usize,
    macro_idx: Option<&crate::memory::ZoneActorIndex>,
) -> Vec<SimEvent> {
    state.tick(world, macro_idx);
    let mut events = Vec::new();
    let world_seed = world.seed_u64(state.universe_id);

    for i in 0..state.zones.len() {
        let p = state.pressure_at_zone(i, macro_idx);
        let phase = state.zones[i].state.cascade_phase;

        // Doc 21 §10: Hazard model — P(phase change) = sigmoid(pressure); deterministic RNG(seed, tick, zone_id).
        let p_f64: f64 = p;
        let threshold_f64: f64 = constants::COLLAPSE_THRESHOLD;
        let steepness_f64: f64 = constants::HAZARD_SIGMOID_STEEPNESS;
 
        let p_transition = 1.0
            / (1.0
                + (-steepness_f64 * (p_f64 - threshold_f64)).exp());
        
        // Xúc xắc hazard tất định. Định danh zone dùng z.id (bền vững), không dùng
        // chỉ số vòng lặp. Xem WORLDOS_MATHEMATICAL_MODEL.md §8.4.
        let roll = rng_unit(
            world_seed,
            state.tick,
            state.zones[i].id as u64,
            STREAM_CASCADE_HAZARD,
        );

        // Chỉ dùng sigmoid: điều kiện `p >= COLLAPSE_THRESHOLD` cộng thêm khiến
        // P_eff ∈ [0.5, 1] — sigmoid không làm mềm ngưỡng mà chỉ điều biến nửa trên.
        // Xem WORLDOS_MATHEMATICAL_MODEL.md §6.2.
        if roll < p_transition {
            // Advance cascade: Normal → Famine → Riots → Collapse (probabilistic)
            let (next_phase, event) = match phase {
                CascadePhase::Normal => (CascadePhase::Famine, SimEvent::Famine),
                CascadePhase::Famine => (CascadePhase::Riots, SimEvent::Riots),
                CascadePhase::Riots => (CascadePhase::Collapse, SimEvent::Collapse),
                CascadePhase::Collapse => (CascadePhase::Collapse, SimEvent::Crisis), // hold Collapse, still emit Crisis
            };
            state.zones[i].state.cascade_phase = next_phase;
            events.push(event.clone());
            if phase == CascadePhase::Normal {
                events.push(SimEvent::Crisis);
            }
            // Trigger Micro Mode if pressure is extremely high (§3.2)
            if p > 0.8 {
                events.push(SimEvent::MicroMode);
                state.trigger_micro_mode(i);
                state.scars.push(crate::types::StructuredScar {
                    tick: state.tick,
                    category: "system_state".to_string(),
                intensity: 0.20, // ghi nhận trạng thái hệ, gần như hành chính
                    description: format!("Micro-Mode Triggered in Zone {}", i),
                    actor_id: None,
                    zone_id: Some(i as u32),
                    caused_by_id: None,
                    metadata: serde_json::json!({
                        "pressure": p,
                        "mode": "micro"
                    }),
                });
            }
            // Escalating entropy/trauma: Famine light, Riots stronger, Collapse heaviest
            let (entropy_step, trauma_step) = match next_phase {
                CascadePhase::Famine => (0.03, 0.02),
                CascadePhase::Riots => (0.05, 0.04),
                CascadePhase::Collapse => (0.08, 0.06),
                CascadePhase::Normal => (0.05, 0.03),
            };
            state.zones[i].state.entropy = (state.zones[i].state.entropy + entropy_step).min(1.0);
            state.zones[i].state.trauma = (state.zones[i].state.trauma + trauma_step).min(1.0);
            state.zones[i].state.update_material_stress();
            state.scars.push(crate::types::StructuredScar {
                tick: state.tick,
                category: "cascade_event".to_string(),
                intensity: 0.70, // đói/bạo loạn/sụp đổ: vết hằn xã hội sâu
                description: format!("Transition to Phase: {}", phase_name(next_phase)),
                actor_id: None,
                zone_id: Some(i as u32),
                caused_by_id: None,
                metadata: serde_json::json!({
                    "phase": phase_name(next_phase),
                    "entropy": state.zones[i].state.entropy,
                    "trauma": state.zones[i].state.trauma,
                    "pressure": p
                }),
            });
            if next_phase == CascadePhase::Collapse {
                state.zones[i].state.active_materials.clear();
                // Doc 21 §4b.II: Reset dynamics — reduce pressure components to avoid runaway collapse.
                state.zones[i].state.entropy = (state.zones[i].state.entropy - 0.1).max(0.0);
                state.zones[i].state.trauma = (state.zones[i].state.trauma - 0.05).max(0.0);
                state.zones[i].state.inequality = (state.zones[i].state.inequality - 0.05).max(0.0);
                state.zones[i].state.update_material_stress();
            }
            // Doc 21 §10: Event cascade — inject pressure into neighbors (no phase change; structural cascade still decides phase).
            let zone_map: std::collections::HashMap<u32, usize> = state.zones.iter()
                .enumerate()
                .map(|(i, z)| (z.id, i))
                .collect();
            let neighbor_ids: Vec<u32> = state.zones[i].neighbors.clone();
            for neighbor_id in neighbor_ids {
                if let Some(&k) = zone_map.get(&neighbor_id) {
                    state.zones[k].state.entropy =
                        (state.zones[k].state.entropy + constants::EVENT_CASCADE_ENTROPY_NEIGHBOR).min(1.0);
                    state.zones[k].state.trauma =
                        (state.zones[k].state.trauma + constants::EVENT_CASCADE_TRAUMA_NEIGHBOR).min(1.0);
                    state.zones[k].state.inequality =
                        (state.zones[k].state.inequality + constants::EVENT_CASCADE_INEQUALITY_NEIGHBOR).min(1.0);
                    state.zones[k].state.update_material_stress();
                }
            }
        } else if p < constants::COLLAPSE_THRESHOLD {
            state.zones[i].state.cascade_phase = CascadePhase::Normal;
            if !state.zones[i].state.agents.is_empty() && p < 0.4 {
                state.resolve_micro_mode(i);
            }
        }

        // Phase 53: Hyper-Agents & Deities (§53)
        let mut deity_interventions = Vec::new();
        for agent in &state.zones[i].state.agents {
            for (idx, &val) in agent.trait_vector.iter().enumerate() {
                if val > 0.95 {
                    deity_interventions.push((agent.id, idx));
                }
            }
        }

        for (agent_id, trait_idx) in deity_interventions {
            events.push(SimEvent::DeityIntervention);
            state.perform_deity_intervention(i, trait_idx);

            // Can thiệp TIÊU THỤ phẩm chất cực đoan đã dùng.
            //
            // Trước đây `perform_deity_intervention` chỉ sửa zone, không chạm agent, nên
            // trait vẫn nằm trên ngưỡng và vòng quét bắn lại mỗi tick — mãi mãi. Đó là
            // ghi một TRẠNG THÁI thường trực như thể nó là SỰ KIỆN lặp lại: đo được
            // 135.663 scar divine_intervention trong 2000 tick, giữ sổ scar luôn ở trần.
            //
            // Tiêu thụ biến nó thành một chu trình phát triển: phẩm chất dâng lên → thần
            // can thiệp → phẩm chất bị tiêu hao → thế giới đã đổi → phẩm chất phải dâng
            // lại (qua trôi/tiến hoá) mới có lần can thiệp tiếp theo.
            if let Some(agent) = state.zones[i]
                .state
                .agents
                .iter_mut()
                .find(|a| a.id == agent_id)
            {
                agent.trait_vector[trait_idx] =
                    (agent.trait_vector[trait_idx] - constants::DEITY_TRAIT_SPEND).max(0.0);
            }
            state.scars.push(crate::types::StructuredScar {
                tick: state.tick,
                category: "divine_intervention".to_string(),
                intensity: 0.15, // bắn rất dày mỗi tick — phải yếu, nếu không sẽ ngập sổ
                description: format!("Deity Intervention triggered by Trait {}", trait_idx),
                actor_id: Some(agent_id),
                zone_id: Some(i as u32),
                caused_by_id: None,
                metadata: serde_json::json!({
                    "trait_index": trait_idx,
                    "impact": "high"
                }),
            });
        }

        // Phase 57: Quantum Realities & Observer Effect (§57)
        let mut collapse_triggered = false;
        let mut entropy_delta = 0.0;
        
        // 1. Immutable check (or scoped mutable) to get changes
        if let Some(overlay) = &state.zones[i].state.quantum_overlay {
            let presence = overlay.observer_presence;
            if presence > 0.1 {
                entropy_delta = 0.01 * presence;
            }
        }

        // 2. Apply entropy change (needs mutable state.zones[i].state)
        if entropy_delta > 0.0 {
            state.zones[i].state.entropy = (state.zones[i].state.entropy + entropy_delta).min(1.0);
        }

        // 3. Update overlay state (needs mutable state.zones[i].state.quantum_overlay)
        if let Some(overlay) = &mut state.zones[i].state.quantum_overlay {
            if overlay.observer_presence > 0.1 {
                if overlay.superposition_depth > 0.5 {
                    overlay.superposition_depth = (overlay.superposition_depth - overlay.probability_decay).max(0.0);
                    if overlay.superposition_depth <= 0.0 {
                        collapse_triggered = true;
                    }
                }
            } else {
                overlay.superposition_depth = (overlay.superposition_depth + 0.02).min(1.0);
            }
        }

        if collapse_triggered {
            events.push(SimEvent::WavefunctionCollapse);
            state.scars.push(crate::types::StructuredScar {
                tick: state.tick,
                category: "quantum_event".to_string(),
                intensity: 0.35, // sự kiện lượng tử
                description: format!("Wavefunction Collapse in Zone {}", i),
                actor_id: None,
                zone_id: Some(i as u32),
                caused_by_id: None,
                metadata: serde_json::json!({
                    "event": "superposition_end"
                }),
            });
        }

        // Phase 61: Spontaneous Birth Trigger (§V9)
        // Criteria: Peak Knowledge + Extreme Order + Structural Coherence
        if state.zones[i].state.embodied_knowledge > 0.95
           && state.zones[i].state.entropy < 0.05
           && state.sci > 0.9 {
            // Low probability check to prevent spawning too fast.
            // Doc 21 §8 / rng.rs: RNG tất định theo (seed, tick, zone_id, stream) — KHÔNG
            // dùng bộ đếm chu kỳ cố định (bug cũ: `(tick+i) % 1000`, seed-independent và
            // khoá theo chỉ số vòng lặp thay vì zone id bền vững). Tỉ lệ 1/1000 giữ nguyên.
            if rng_bernoulli(
                world_seed,
                state.tick,
                state.zones[i].id as u64,
                STREAM_COSMOGENESIS,
                1.0 / 1000.0,
            ) {
                events.push(SimEvent::Cosmogenesis);
                state.scars.push(crate::types::StructuredScar {
                    tick: state.tick,
                    category: "singularity".to_string(),
                intensity: 0.95, // điểm kỳ dị: gần như không thể mạnh hơn
                    description: format!("COSMOGENESIS: A child universe is born in Zone {}", i),
                    actor_id: None,
                    zone_id: Some(i as u32),
                    caused_by_id: None,
                    metadata: serde_json::json!({
                        "knowledge": state.zones[i].state.embodied_knowledge,
                        "sci": state.sci
                    }),
                });
            }
        }
    }

    if state.check_meta_cycle() {
        events.push(SimEvent::MetaCycle);
    }

    // Doc 21 §8: Black Swan — Bernoulli thật. Công thức cũ cho đúng 10304 tick một lần
    // trên mọi seed. Xem WORLDOS_MATHEMATICAL_MODEL.md §8.3.
    const BLACK_SWAN_PROB: f64 = 1.0 / 10_000.0;
    if !state.zones.is_empty()
        && rng_bernoulli(world_seed, state.tick, 0, STREAM_BLACK_SWAN, BLACK_SWAN_PROB)
    {
        // Chọn zone theo id, không theo thứ tự lưu trữ trong Vec: cùng roll phải trúng
        // cùng zone bất kể mảng `state.zones` bị sắp xếp lại. Sắp xếp id trước rồi lấy
        // chỉ số roll — giữ nguyên phân bố đều trên đúng `zones.len()` zone hiện có, chỉ
        // đổi ĐƯỜNG ánh xạ từ index sang id để không phụ thuộc thứ tự mảng.
        let mut sorted_ids: Vec<u32> = state.zones.iter().map(|z| z.id).collect();
        sorted_ids.sort_unstable();
        let roll = rng(world_seed, state.tick, 1, STREAM_BLACK_SWAN) % sorted_ids.len() as u64;
        let picked_id = sorted_ids[roll as usize];
        let zone_idx = state.zones.iter().position(|z| z.id == picked_id)
            .expect("picked_id được lấy từ chính state.zones nên luôn tồn tại");
        let shock_type = rng(world_seed, state.tick, 2, STREAM_BLACK_SWAN) % 3;
        state.zones[zone_idx].state.entropy = (state.zones[zone_idx].state.entropy + 0.2).min(1.0);
        state.zones[zone_idx].state.trauma = (state.zones[zone_idx].state.trauma + 0.15).min(1.0);
        state.zones[zone_idx].state.update_material_stress();
        let event = match shock_type {
            0 => SimEvent::BlackSwanMeteor,
            1 => SimEvent::BlackSwanPlague,
            _ => SimEvent::BlackSwanProphet,
        };
        events.push(event.clone());
        state.scars.push(crate::types::StructuredScar {
            tick: state.tick,
            category: "black_swan".to_string(),
                intensity: 0.85, // thiên nga đen: hiếm và định hình lịch sử
            description: format!("Black Swan Event: {:?}", event),
            actor_id: None,
            zone_id: Some(picked_id),
            caused_by_id: None,
            metadata: serde_json::json!({
                "type": format!("{:?}", event),
                "entropy_impact": 0.2,
                "trauma_impact": 0.15
            }),
        });
    }

    // Limit cascade depth
    if events.len() > max_cascade {
        events.truncate(max_cascade);
    }

    // Vòng đời sổ scar: tiêu tán, khải lộ, chặn trần. Chạy SAU khi mọi nguồn phát của
    // tick này đã đẩy scar vào sổ. Không có bước này, `state.scars` là mảng chỉ-append:
    // đo được 149.442 mục và 29,5 MB JSON ở tick 2000.
    let genome = world.genome.clone().unwrap_or_default();
    crate::scar_ledger::tick_scar_ledger(state, world_seed, &genome);

    events
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

    fn world_config() -> WorldConfig {
        WorldConfig { 
            world_id: 1, 
            axiom: None, 
            world_seed: None, 
            origin: String::new(), 
            genome: None,
            behavior_graph: None,
            ..Default::default()
        }
    }

    fn set_high_pressure(state: &mut UniverseState, zone_idx: usize) {
        let z = &mut state.zones[zone_idx].state;
        z.entropy = 0.95;
        z.trauma = 0.95;
        z.material_stress = 0.95;
        z.inequality = 0.95;
        z.regional_scars = 1.0;
    }

    #[test]
    fn test_cascade_phase_famine_riots_collapse() {
        let world = world_config();
        let mut state = UniverseState::with_one_zone(1, 100.0);
        set_high_pressure(&mut state, 0);
        assert!(state.pressure_at_zone(0, None) >= constants::COLLAPSE_THRESHOLD);

        // Hazard model: P(phase change) = sigmoid(pressure); may need several ticks to advance.
        let mut seen_famine = false;
        let mut seen_riots = false;
        let mut seen_collapse = false;
        for _ in 0..20 {
            set_high_pressure(&mut state, 0);
            let _ev = tick_with_cascade(&mut state, &world, 20, None);
            match state.zones[0].state.cascade_phase {
                CascadePhase::Famine => seen_famine = true,
                CascadePhase::Riots => seen_riots = true,
                CascadePhase::Collapse => {
                    seen_collapse = true;
                    assert!(state.zones[0].state.active_materials.is_empty());
                    break;
                }
                _ => {}
            }
            if seen_collapse {
                break;
            }
        }
        assert!(seen_famine, "With high pressure, Famine should eventually occur");
        assert!(seen_riots, "With high pressure, Riots should eventually occur");
        assert!(seen_collapse, "With high pressure, Collapse should eventually occur");
    }

    fn seeded_world(seed: u64) -> WorldConfig {
        WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        }
    }

    /// HỒI QUY phát hiện #3: khoảng cách giữa các black swan phải KHÔNG ĐỀU.
    ///
    /// ⚠️ Bản đầu chỉ khẳng định "không phải mọi khoảng cách bằng nhau". Công thức cũ
    /// cho 13/14 khoảng cách đúng 10304 cộng đúng một ngoại lệ 7984 (do wrap ở 2^64) —
    /// đủ để PASS dù metronome còn nguyên. Đã kiểm chứng thực nghiệm.
    ///
    /// Đo bằng "mode share": tỉ lệ khoảng cách trùng với giá trị phổ biến nhất.
    /// Metronome cho 0.929; RNG mới cho 0.056–0.125 trên 10 seed. Ngưỡng 0.30.
    #[test]
    fn test_black_swan_gaps_are_irregular() {
        use std::collections::HashMap;

        let world = seeded_world(2026);
        let mut state = UniverseState::with_one_zone(1, 100.0);

        let mut hits = Vec::new();
        for _ in 0..150_000u64 {
            let events = tick_with_cascade(&mut state, &world, 20, None);
            if events.iter().any(|e| {
                matches!(
                    e,
                    SimEvent::BlackSwanMeteor | SimEvent::BlackSwanPlague | SimEvent::BlackSwanProphet
                )
            }) {
                hits.push(state.tick);
            }
        }

        assert!(hits.len() >= 6, "quá ít black swan để kết luận: {}", hits.len());
        let gaps: Vec<u64> = hits.windows(2).map(|w| w[1] - w[0]).collect();

        let mut counts: HashMap<u64, usize> = HashMap::new();
        for g in &gaps {
            *counts.entry(*g).or_insert(0) += 1;
        }
        let mode = *counts.values().max().unwrap();
        let share = mode as f64 / gaps.len() as f64;

        assert!(
            share < 0.30,
            "{:.3} số khoảng cách trùng một giá trị (gaps={:?}) — metronome cho 0.929",
            share, gaps
        );
    }

    /// HỒI QUY nhiều-zone (thay cho `test_hazard_rolls_are_not_an_arithmetic_progression`,
    /// đã xoá vì không gọi `tick_with_cascade` và trùng
    /// `rng::tests::test_consecutive_deltas_are_not_constant`).
    ///
    /// Công thức cũ `roll_i(t) = (((seed+t)*31 + i) * GOLD mod 2^64) mod 1e4 / 1e4` cộng
    /// đúng `i*GOLD` trước khi nhân — cùng một hằng số mỗi tick, cho MỌI zone. Hệ quả:
    /// `roll_1(t) - roll_0(t)` gần như đông cứng suốt các t. Zone gần ngưỡng collapse vì
    /// vậy trôi cùng pha với nhau thay vì tách biệt.
    ///
    /// ⚠️ Phép kiểm "có tồn tại một t mà hiệu khác giá trị đầu" KHÔNG phân biệt được hai
    /// công thức: vì `10000` không chia hết `2^64`, hiệu (đã rút gọn mod 10000) của công
    /// thức cũ vẫn lật qua lại giữa ĐÚNG HAI giá trị (0.1515 và 0.3131 tại seed=2026, do
    /// phép cộng có tràn số mod 2^64 hay không) — "any variation" vẫn PASS trên bản cũ.
    /// Đo bằng SỐ GIÁ TRỊ PHÂN BIỆT của hiệu qua nhiều tick mới phân biệt được: bản cũ
    /// cho đúng 2 giá trị phân biệt trên 64 mẫu (range 0.1616); bản mới cho 64/64 giá trị
    /// phân biệt (range 0.9686). Đã kiểm chứng thực nghiệm với công thức cũ chép lại y hệt.
    #[test]
    fn test_hazard_roll_offset_between_zones_varies_over_time() {
        use crate::rng::{rng_unit, STREAM_CASCADE_HAZARD};

        let seed = 2026u64;
        let diffs: Vec<f64> = (0..64u64)
            .map(|t| {
                let a = rng_unit(seed, t, 0, STREAM_CASCADE_HAZARD);
                let b = rng_unit(seed, t, 1, STREAM_CASCADE_HAZARD);
                ((a - b) + 1.0) % 1.0
            })
            .collect();

        let mut rounded: Vec<i64> = diffs.iter().map(|v| (v * 1e6).round() as i64).collect();
        rounded.sort();
        rounded.dedup();

        assert!(
            rounded.len() > 10,
            "hiệu roll giữa hai zone chỉ nhận {} giá trị phân biệt trên {} tick (diffs={:?}) \
             — hai zone có thể vẫn khoá pha kiểu công thức cũ",
            rounded.len(), diffs.len(), diffs
        );
    }

    /// FORWARD GUARD (không phải hồi quy): xác nhận áp lực từ một zone Collapse thực sự
    /// lan sang zone láng giềng. Cả công thức RNG cũ lẫn mới đều chạy qua đúng nhánh
    /// lan truyền này (nó không phụ thuộc xúc xắc hazard của láng giềng), nên test này
    /// không phân biệt được hai bản — nó chỉ canh hành vi nhiều-zone không bị vỡ trong
    /// tương lai.
    #[test]
    fn test_collapse_pressure_propagates_to_neighbor_zone() {
        let world = seeded_world(2026);
        let mut state = UniverseState::new(1);
        for i in 0..2u32 {
            let z = ZoneState::new(100.0);
            state.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
        }
        state.zones[0].neighbors = vec![1];
        state.zones[1].neighbors = vec![0];

        let neighbor_entropy_before = state.zones[1].state.entropy;
        let neighbor_trauma_before = state.zones[1].state.trauma;

        let mut propagated = false;
        for _ in 0..200 {
            set_high_pressure(&mut state, 0);
            let _ev = tick_with_cascade(&mut state, &world, 20, None);
            if state.zones[1].state.entropy > neighbor_entropy_before
                || state.zones[1].state.trauma > neighbor_trauma_before
            {
                propagated = true;
                break;
            }
        }

        assert!(
            propagated,
            "áp lực từ zone 0 (high pressure) không lan sang zone 1 (láng giềng) sau 200 tick"
        );
    }

    /// Cùng seed → cùng quỹ đạo. Đây là bất biến trung tâm của P0.
    #[test]
    fn test_same_seed_reproduces_exactly() {
        let world = seeded_world(777);
        let mut a = UniverseState::with_one_zone(1, 100.0);
        let mut b = UniverseState::with_one_zone(1, 100.0);
        for _ in 0..500 {
            tick_with_cascade(&mut a, &world, 20, None);
            tick_with_cascade(&mut b, &world, 20, None);
        }
        assert_eq!(a.global_entropy, b.global_entropy);
        assert_eq!(a.sci, b.sci);
        assert_eq!(a.scars.len(), b.scars.len());
    }

    /// Bất biến toàn kernel: hai seed khác nhau phải cho lịch sử khác nhau.
    ///
    /// ⚠️ Đây KHÔNG phải test hồi quy riêng cho cascade — code cũ cũng đọc `world_seed`.
    /// Nó canh một bất biến rộng hơn: seed phải thực sự lan vào trạng thái.
    ///
    /// Hai bản trước đều hỏng vì chọn sai đại lượng quan sát. Bản đầu so `global_entropy`
    /// và `scars.len()` — cả hai bão hoà về cùng giá trị bất kể seed, nên chỉ còn nhánh
    /// black swan (p=1e-4) phân biệt được, cho ~70% xác suất fail oan. Bản thứ hai ghim
    /// áp lực để sigmoid = 0.5, nhưng `update_material_stress()` trong `local_update`
    /// tính lại `material_stress` sau khi ghim, nên Π chỉ đạt 0.733 và nhánh hazard không
    /// bao giờ được vào.
    ///
    /// Bản này dựa vào trôi văn hoá — có seed, áp ngay từ tick đầu, hoàn toàn tất định.
    /// Khởi tạo ở 0.5 để drift âm không bị clamp về 0 cho cả hai seed.
    #[test]
    fn test_different_seeds_produce_different_histories() {
        fn history(seed: u64) -> (f64, String) {
            let world = seeded_world(seed);
            let mut state = UniverseState::with_one_zone(1, 100.0);
            {
                let c = &mut state.zones[0].state.cultural;
                c.innovation_openness = 0.5;
                c.myth_belief = 0.5;
            }
            for _ in 0..200 {
                tick_with_cascade(&mut state, &world, 20, None);
            }
            (
                state.zones[0].state.cultural.innovation_openness,
                serde_json::to_string(&state).expect("state phải serialize được"),
            )
        }

        let (openness_a, json_a) = history(1);
        let (openness_b, json_b) = history(2);

        assert_ne!(
            openness_a, openness_b,
            "trôi văn hoá giống hệt nhau ({}) — seed không lan vào trạng thái",
            openness_a
        );
        assert_ne!(json_a, json_b, "toàn bộ state sau 200 tick giống hệt nhau");
    }

    /// Ghim điều kiện cổng Cosmogenesis (embodied_knowledge>0.95, entropy<0.05, sci>0.9)
    /// mỗi tick TRƯỚC khi gọi `tick_with_cascade`, để cổng luôn mở và chỉ còn xúc xắc
    /// Cosmogenesis quyết định có sự kiện hay không. `sci` được `global_update` tính lại
    /// mỗi tick từ `material_stress` và `global_entropy` nên không ghim trực tiếp được —
    /// ghim `material_stress = 0.0` và `entropy` thấp để nó tự đạt > 0.9.
    fn cosmogenesis_hits(seed: u64, ticks: u64) -> Vec<u64> {
        let world = seeded_world(seed);
        let mut state = UniverseState::with_one_zone(1, 100.0);
        let mut hits = Vec::new();
        for _ in 0..ticks {
            {
                let z = &mut state.zones[0].state;
                z.embodied_knowledge = 0.99;
                z.entropy = 0.01;
                z.material_stress = 0.0;
            }
            let events = tick_with_cascade(&mut state, &world, 20, None);
            if events.iter().any(|e| matches!(e, SimEvent::Cosmogenesis)) {
                hits.push(state.tick);
            }
        }
        hits
    }

    /// HỒI QUY M5: Cosmogenesis phải là Bernoulli tất định theo (seed, tick, zone_id),
    /// KHÔNG phải bộ đếm chu kỳ cố định `(tick + chỉ_số_vòng_lặp) % 1000`.
    ///
    /// Bug cũ hỏng theo hai cách một test phải bắt được CẢ HAI:
    /// 1. Seed-independent: mọi seed cho ĐÚNG CÙNG một chuỗi tick cosmogenesis (vì công
    ///    thức cũ không hề đọc world_seed).
    /// 2. Chu kỳ cố định: khoảng cách giữa hai sự kiện liên tiếp luôn đúng 1000 (trừ tick
    ///    khởi động), không biến thiên như một Bernoulli(1/1000) thật.
    ///
    /// Bite-check trên code CHƯA sửa (`(state.tick + i as u64) % 1000 == 0`, với zone đơn
    /// nên `i = 0`): `cosmogenesis_hits(11, 5000)` và `cosmogenesis_hits(22, 5000)` cho
    /// HỆT một danh sách `[1000, 2000, 3000, 4000, 5000]` — `assert_ne!` bên dưới FAIL.
    /// (Xác nhận bằng chạy thực tế — xem báo cáo.)
    #[test]
    fn test_cosmogenesis_is_seed_dependent_with_irregular_gaps() {
        const TICKS: u64 = 20_000;
        let hits_a = cosmogenesis_hits(11, TICKS);
        let hits_b = cosmogenesis_hits(22, TICKS);

        // p=1/1000 trên 20k tick kỳ vọng ~20 lần; độ lệch chuẩn ~4.47. Ngưỡng 5 là biên an
        // toàn rất xa dưới kỳ vọng, chỉ để bắt lỗi cấu hình fixture (gate không mở được).
        assert!(hits_a.len() >= 5, "quá ít cosmogenesis để kết luận: {:?}", hits_a);
        assert!(hits_b.len() >= 5, "quá ít cosmogenesis để kết luận: {:?}", hits_b);

        assert_ne!(
            hits_a, hits_b,
            "hai seed khác nhau (11 và 22) cho ĐÚNG CÙNG chuỗi tick cosmogenesis {:?} \
             — vẫn là bộ đếm chu kỳ cố định, seed không được dùng",
            hits_a
        );

        let gaps: Vec<u64> = hits_a.windows(2).map(|w| w[1] - w[0]).collect();
        let first = gaps[0];
        assert!(
            gaps.iter().any(|&g| g != first),
            "mọi khoảng cách cosmogenesis đều bằng {} trên {:?} — vẫn là bộ đếm nhịp cố định 1000",
            first, hits_a
        );
    }

    /// HỒI QUY M5 (black swan): zone bị chọn phải theo ID, không theo thứ tự lưu trữ
    /// trong `state.zones`. Xây hai state GIỐNG HỆT nhau về nội dung (cùng 2 zone id 3 và
    /// 9) nhưng khai báo Vec theo thứ tự ngược nhau, chạy cùng seed — ZONE THỰC SỰ bị Black
    /// Swan tác động (đọc bằng cú nhảy entropy, không đọc `scar.zone_id`) phải KHỚP theo id
    /// giữa hai thứ tự mảng.
    ///
    /// ⚠️ Bản đầu của test này đọc `scar.zone_id` (do `tick_with_cascade` tự ghi) để biết
    /// zone bị trúng. Nhưng chính TRƯỜNG ĐÓ là nơi bug nằm: code cũ ghi
    /// `zone_id: Some(zone_idx as u32)` — tức ghi THẲNG chỉ số mảng, không tra ngược ra id
    /// thật. Vì `roll % zones.len()` không phụ thuộc thứ tự mảng, chỉ số roll ra giống hệt
    /// nhau ở cả hai thứ tự — nên so sánh `zone_id` kiểu đó khớp nhau ngay cả trên code
    /// CHƯA sửa, làm test không thể fail (đã xác nhận bằng chạy thực tế — xem báo cáo).
    /// Sửa bằng cách đọc trực tiếp zone nào THỰC SỰ đổi entropy sau tick đó, tra theo id.
    #[test]
    fn test_black_swan_target_is_order_independent_by_zone_id() {
        fn build(order: [u32; 2]) -> UniverseState {
            let mut s = UniverseState::new(1);
            for &id in &order {
                s.zones.push(ZoneStateSerial { id, state: ZoneState::new(100.0), neighbors: vec![] });
            }
            s
        }

        let world = seeded_world(2026);
        let mut forward = build([3, 9]);
        let mut reversed = build([9, 3]);

        let mut forward_hits: Vec<(u64, u32)> = Vec::new();
        let mut reversed_hits: Vec<(u64, u32)> = Vec::new();

        // BLACK_SWAN_PROB = 1/10_000 (xem nhánh Black Swan phía trên) — cần nhiều tick để
        // có đủ mẫu; 200_000 tick khớp với ngưỡng của test_black_swan_gaps_are_irregular.
        for _ in 0..200_000u64 {
            // Ghim entropy thấp và material_stress = 0 mỗi tick trước khi gọi: (a) tránh
            // cascade hazard tự nổ (loại nhiễu từ nguồn entropy khác Black Swan), và (b)
            // tránh entropy bão hoà về 1.0 qua hàng trăm nghìn tick, khiến cú nhảy +0.2 của
            // Black Swan không còn phát hiện được (bị `.min(1.0)` che mất).
            for z in forward.zones.iter_mut() {
                z.state.entropy = 0.1;
                z.state.material_stress = 0.0;
            }
            for z in reversed.zones.iter_mut() {
                z.state.entropy = 0.1;
                z.state.material_stress = 0.0;
            }

            tick_with_cascade(&mut forward, &world, 20, None);
            tick_with_cascade(&mut reversed, &world, 20, None);

            // Black Swan cộng thẳng +0.2 vào entropy (xem nhánh phía trên); từ mốc ghim
            // 0.1 + trôi nền nhỏ (ENTROPY_DRIFT_PER_TICK = 0.003), > 0.25 chỉ đạt được khi
            // Black Swan trúng đúng zone đó trong tick này.
            for z in &forward.zones {
                if z.state.entropy > 0.25 {
                    forward_hits.push((forward.tick, z.id));
                }
            }
            for z in &reversed.zones {
                if z.state.entropy > 0.25 {
                    reversed_hits.push((reversed.tick, z.id));
                }
            }
        }

        assert!(forward_hits.len() >= 3, "quá ít black swan để kết luận: {:?}", forward_hits);
        assert_eq!(
            forward_hits, reversed_hits,
            "đảo thứ tự khai báo zone trong Vec làm đổi zone (theo id) bị Black Swan đánh \
             trúng — vẫn chọn theo chỉ số mảng thay vì zone id"
        );
    }

    /// HỒI QUY phát hiện #12: áp lực dưới ngưỡng vẫn phải có xác suất chuyển pha
    /// khác 0 (nhỏ), thay vì bị chặn cứng về 0.
    #[test]
    fn test_pressure_below_threshold_can_still_transition() {
        let world = seeded_world(31337);
        let mut fired = false;

        for trial in 0..400u64 {
            let mut state = UniverseState::with_one_zone(1, 100.0);
            state.tick = trial;
            {
                let z = &mut state.zones[0].state;
                // Π ≈ 0.2*0.7 + 0.3*0.7 + 0.2*0.7 + 0.3*0.7 = 0.7 — dưới 0.85
                z.inequality = 0.7;
                z.entropy = 0.7;
                z.trauma = 0.7;
                z.material_stress = 0.7;
            }
            let p = state.pressure_at_zone(0, None);
            assert!(p < constants::COLLAPSE_THRESHOLD, "kịch bản test sai: Π = {}", p);

            tick_with_cascade(&mut state, &world, 20, None);
            if state.zones[0].state.cascade_phase != CascadePhase::Normal {
                fired = true;
                break;
            }
        }

        assert!(
            fired,
            "áp lực 0.7 không bao giờ chuyển pha trong 400 lần thử — ngưỡng cứng vẫn còn"
        );
    }

    /// Áp lực zone phải >= 0.4, nếu không `resolve_micro_mode` dọn sạch agent ngay
    /// trong tick đó và vòng quét thần không còn ai để xét.
    fn keep_agents_alive(state: &mut UniverseState) {
        let z = &mut state.zones[0].state;
        z.entropy = 0.6;
        z.trauma = 0.5;
        z.inequality = 0.5;
        z.update_material_stress();
    }

    /// Can thiệp thần thánh phải là SỰ KIỆN, không phải trạng thái.
    ///
    /// Trước đây vòng quét bắn một scar mỗi tick cho mỗi agent có trait > 0.95, và
    /// `perform_deity_intervention` chỉ sửa zone chứ không chạm trait — nên trait vẫn
    /// nằm trên ngưỡng và nó bắn lại mãi mãi. Đo được: 135.663 scar
    /// `divine_intervention` trong 2000 tick, giữ sổ scar luôn ở trần và làm cổng khải
    /// lộ nổ mỗi tick thay vì là một cột mốc.
    #[test]
    fn test_deity_intervention_fires_once_not_every_tick() {
        use crate::agent::{Agent, Archetype};

        let world = seeded_world(4242);
        let mut state = UniverseState::with_one_zone(1, 100.0);
        let mut traits = [0.5; 17];
        traits[8] = 0.99; // Intellect, vượt ngưỡng
        state.zones[0].state.agents.push(Agent::new(1, traits, Archetype::Opportunist));
        keep_agents_alive(&mut state);

        for t in 0..40u64 {
            state.tick = t;
            tick_with_cascade(&mut state, &world, 20, None);
        }

        let divine = state
            .scars
            .iter()
            .filter(|s| s.category == "divine_intervention")
            .count();
        assert!(
            divine <= 2,
            "40 tick sinh ra {} scar divine_intervention — vẫn ghi trạng thái như sự kiện",
            divine
        );
    }

    /// Can thiệp phải TIÊU THỤ phẩm chất cực đoan đã dùng.
    #[test]
    fn test_deity_intervention_spends_the_trait() {
        use crate::agent::{Agent, Archetype};

        let world = seeded_world(4242);
        let mut state = UniverseState::with_one_zone(1, 100.0);
        let mut traits = [0.5; 17];
        traits[8] = 0.99;
        state.zones[0].state.agents.push(Agent::new(1, traits, Archetype::Opportunist));
        keep_agents_alive(&mut state);

        state.tick = 1;
        tick_with_cascade(&mut state, &world, 20, None);

        let after = state.zones[0].state.agents[0].trait_vector[8];
        assert!(
            after < 0.95,
            "trait vẫn ở {} sau can thiệp — không tiêu thụ gì, nên sẽ bắn lại ngay tick sau",
            after
        );
    }

    /// Nhưng phải bắn LẠI được khi phẩm chất dâng lên lần nữa — đây là chu trình
    /// phát triển, không phải cổng dùng-một-lần.
    #[test]
    fn test_deity_intervention_can_fire_again_after_trait_recovers() {
        use crate::agent::{Agent, Archetype};

        let world = seeded_world(4242);
        let mut state = UniverseState::with_one_zone(1, 100.0);
        let mut traits = [0.5; 17];
        traits[8] = 0.99;
        state.zones[0].state.agents.push(Agent::new(1, traits, Archetype::Opportunist));
        keep_agents_alive(&mut state);

        state.tick = 1;
        tick_with_cascade(&mut state, &world, 20, None);
        let first = state.scars.iter().filter(|s| s.category == "divine_intervention").count();

        // phẩm chất dâng lại
        state.zones[0].state.agents[0].trait_vector[8] = 0.99;
        state.tick = 2;
        tick_with_cascade(&mut state, &world, 20, None);
        let second = state.scars.iter().filter(|s| s.category == "divine_intervention").count();

        assert!(second > first, "trait dâng lại mà thần không can thiệp nữa: {} -> {}", first, second);
    }
}
