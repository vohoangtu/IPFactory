use std::collections::HashMap;
use crate::constants;
use crate::types::{UniverseState, WorldConfig, CulturalVector, CivilizationFields, CascadePhase, Fix};
use crate::memory::ZoneActorIndex;

/// System for Phase 3: Diffusion and Flow.
/// Processes entropy, tech, culture, population, and trade flow between zones (including ghost zones).
pub fn run(state: &mut UniverseState, world: &WorldConfig, _macro_idx: Option<&ZoneActorIndex>) {
    let genome = world.genome.clone().unwrap_or_default();
    let world_seed = world.seed_u64(state.universe_id);
    let n_len_total = state.zones.len();
    if n_len_total == 0 { return; }

    let mut entropy_deltas = vec![0.0; n_len_total];
    let mut tech_deltas = vec![0.0; n_len_total];
    let mut culture_deltas = vec![CulturalVector::default(); n_len_total];
    let mut civ_field_deltas = vec![CivilizationFields::default(); n_len_total];
    let mut population_deltas = vec![0.0_f64; n_len_total];
    let mut trade_deltas = vec![0.0_f64; n_len_total];

    // Effective wealth per zone for trade flow
    let effective_wealth: Vec<f64> = state.zones.iter()
        .map(|z| {
            let base = if z.state.resource_capacity > 1e-9 {
                (z.state.resource_capacity * 1.5 + 0.5).min(1.0)
            } else {
                ((z.state.base_mass * 0.01 + 1.0) * (1.0 - z.state.material_stress * 0.5) + z.state.free_energy * 0.001).min(1.0)
            };
            if z.state.wealth_proxy > 1e-9 {
                z.state.wealth_proxy
            } else {
                base
            }
        })
        .collect();

    // Population pressure per zone
    let population_pressures: Vec<f64> = state.zones.iter()
        .map(|z| {
            let resources = if z.state.resource_capacity > 1e-9 {
                (z.state.resource_capacity * 1.5 + 0.5).max(0.1)
            } else {
                (z.state.base_mass * 0.01 + 1.0) * (1.0 - z.state.material_stress * 0.5) + z.state.free_energy * 0.001
            };
            (z.state.population_proxy + 1e-6) / (resources + 1e-6)
        })
        .collect();

    let zone_map: HashMap<u32, usize> = state.zones.iter().enumerate().map(|(idx, z)| (z.id, idx)).collect();
    let ghost_map: HashMap<u32, usize> = state.ghost_zones.iter().enumerate().map(|(idx, gz)| (gz.id, idx)).collect();

    for i in 0..n_len_total {
        let zone = &state.zones[i];
        let n_neigh = zone.neighbors.len() as f64;
        if n_neigh < 1e-9 { continue; }
        
        let phase_factor = phase_diffusion_factor(zone.state.cascade_phase);

        let mut s_diff_sum = 0.0;
        let mut t_diff_sum = 0.0;
        let mut c_diff_sum = CulturalVector::default();
        let mut civ_diff_sum = CivilizationFields::default();

        for &id in &zone.neighbors {
            if let Some(&j) = zone_map.get(&id) {
                let neighbor = &state.zones[j];
                s_diff_sum += neighbor.state.entropy - zone.state.entropy;
                t_diff_sum += neighbor.state.knowledge_frontier - zone.state.knowledge_frontier;
                
                c_diff_sum.tradition_rigidity += neighbor.state.cultural.tradition_rigidity - zone.state.cultural.tradition_rigidity;
                c_diff_sum.innovation_openness += neighbor.state.cultural.innovation_openness - zone.state.cultural.innovation_openness;
                c_diff_sum.collective_trust += neighbor.state.cultural.collective_trust - zone.state.cultural.collective_trust;
                c_diff_sum.violence_tolerance += neighbor.state.cultural.violence_tolerance - zone.state.cultural.violence_tolerance;
                c_diff_sum.institutional_respect += neighbor.state.cultural.institutional_respect - zone.state.cultural.institutional_respect;
                c_diff_sum.myth_belief += neighbor.state.cultural.myth_belief - zone.state.cultural.myth_belief;

                civ_diff_sum.survival += neighbor.state.civ_fields.survival - zone.state.civ_fields.survival;
                civ_diff_sum.reproduction += neighbor.state.civ_fields.reproduction - zone.state.civ_fields.reproduction;
                civ_diff_sum.wealth += neighbor.state.civ_fields.wealth - zone.state.civ_fields.wealth;
                civ_diff_sum.power += neighbor.state.civ_fields.power - zone.state.civ_fields.power;
                civ_diff_sum.knowledge += neighbor.state.civ_fields.knowledge - zone.state.civ_fields.knowledge;
                civ_diff_sum.meaning += neighbor.state.civ_fields.meaning - zone.state.civ_fields.meaning;
                civ_diff_sum.status += neighbor.state.civ_fields.status - zone.state.civ_fields.status;
                civ_diff_sum.belonging += neighbor.state.civ_fields.belonging - zone.state.civ_fields.belonging;
            } else if let Some(&k) = ghost_map.get(&id) {
                let ghost = &state.ghost_zones[k].state_snapshot.state;
                s_diff_sum += ghost.entropy - zone.state.entropy;
                t_diff_sum += ghost.knowledge_frontier - zone.state.knowledge_frontier;
                
                c_diff_sum.tradition_rigidity += ghost.cultural.tradition_rigidity - zone.state.cultural.tradition_rigidity;
                c_diff_sum.innovation_openness += ghost.cultural.innovation_openness - zone.state.cultural.innovation_openness;
                c_diff_sum.collective_trust += ghost.cultural.collective_trust - zone.state.cultural.collective_trust;
                c_diff_sum.violence_tolerance += ghost.cultural.violence_tolerance - zone.state.cultural.violence_tolerance;
                c_diff_sum.institutional_respect += ghost.cultural.institutional_respect - zone.state.cultural.institutional_respect;
                c_diff_sum.myth_belief += ghost.cultural.myth_belief - zone.state.cultural.myth_belief;

                civ_diff_sum.survival += ghost.civ_fields.survival - zone.state.civ_fields.survival;
                civ_diff_sum.reproduction += ghost.civ_fields.reproduction - zone.state.civ_fields.reproduction;
                civ_diff_sum.wealth += ghost.civ_fields.wealth - zone.state.civ_fields.wealth;
                civ_diff_sum.power += ghost.civ_fields.power - zone.state.civ_fields.power;
                civ_diff_sum.knowledge += ghost.civ_fields.knowledge - zone.state.civ_fields.knowledge;
                civ_diff_sum.meaning += ghost.civ_fields.meaning - zone.state.civ_fields.meaning;
                civ_diff_sum.status += ghost.civ_fields.status - zone.state.civ_fields.status;
                civ_diff_sum.belonging += ghost.civ_fields.belonging - zone.state.civ_fields.belonging;
            }
        }
        
        // beta theo từng vùng — xem zone_params.rs
        let zp = crate::zone_params::ZoneParams::derive(&genome, world_seed, zone.id);
        let beta_zone = zp.diffusion_rate * phase_factor;
        entropy_deltas[i] = beta_zone * s_diff_sum / n_neigh;
        tech_deltas[i] = beta_zone * 0.5 * t_diff_sum / n_neigh;
        
        culture_deltas[i].tradition_rigidity = beta_zone * c_diff_sum.tradition_rigidity / n_neigh;
        culture_deltas[i].innovation_openness = beta_zone * c_diff_sum.innovation_openness / n_neigh;
        culture_deltas[i].collective_trust = beta_zone * c_diff_sum.collective_trust / n_neigh;
        culture_deltas[i].violence_tolerance = beta_zone * c_diff_sum.violence_tolerance / n_neigh;
        culture_deltas[i].institutional_respect = beta_zone * c_diff_sum.institutional_respect / n_neigh;
        culture_deltas[i].myth_belief = beta_zone * c_diff_sum.myth_belief / n_neigh;

        civ_field_deltas[i].survival = beta_zone * civ_diff_sum.survival / n_neigh;
        civ_field_deltas[i].reproduction = beta_zone * civ_diff_sum.reproduction / n_neigh;
        civ_field_deltas[i].wealth = beta_zone * civ_diff_sum.wealth / n_neigh;
        civ_field_deltas[i].power = beta_zone * civ_diff_sum.power / n_neigh;
        civ_field_deltas[i].knowledge = beta_zone * civ_diff_sum.knowledge / n_neigh;
        civ_field_deltas[i].meaning = beta_zone * civ_diff_sum.meaning / n_neigh;
        civ_field_deltas[i].status = beta_zone * civ_diff_sum.status / n_neigh;
        civ_field_deltas[i].belonging = beta_zone * civ_diff_sum.belonging / n_neigh;

        // Flow deltas
        let pi = population_pressures[i];
        let wi = effective_wealth[i];

        for &id in &zone.neighbors {
            let (pj, wj) = if let Some(&j) = zone_map.get(&id) {
                (population_pressures[j], effective_wealth[j])
            } else if let Some(&k) = ghost_map.get(&id) {
                let ghost = &state.ghost_zones[k].state_snapshot.state;
                let resources = if ghost.resource_capacity > 1e-9 {
                    (ghost.resource_capacity * 1.5 + 0.5).max(0.1)
                } else {
                    (ghost.base_mass * 0.01 + 1.0) * (1.0 - ghost.material_stress * 0.5) + ghost.free_energy * 0.001
                };
                let g_pj = (ghost.population_proxy + 1e-6) / (resources + 1e-6);
                let g_wj = if ghost.wealth_proxy > 1e-9 { ghost.wealth_proxy } else { 0.5 };
                (g_pj, g_wj)
            } else {
                continue;
            };

            // Population flow
            if pi > pj {
                let flow = (constants::POPULATION_FLOW_COEFFICIENT * (pi - pj) / n_neigh)
                    .min(constants::MAX_POPULATION_FLOW_PER_TICK);
                population_deltas[i] -= flow;
                if let Some(&j) = zone_map.get(&id) {
                    population_deltas[j] += flow;
                }
            }

            // Trade flow
            if (zone.id as u64) < (id as u64) {
                let flow = (constants::TRADE_FLOW_COEFFICIENT * (wi - wj) / n_neigh)
                    .max(-constants::MAX_TRADE_FLOW_PER_TICK)
                    .min(constants::MAX_TRADE_FLOW_PER_TICK);
                trade_deltas[i] -= flow;
                if let Some(&j) = zone_map.get(&id) {
                    trade_deltas[j] += flow;
                }
            }
        }
    }

    // Apply all deltas
    for i in 0..n_len_total {
        let z = &mut state.zones[i];
        z.state.entropy = (z.state.entropy + entropy_deltas[i]).clamp(0.0, 1.0);
        z.state.knowledge_frontier = (z.state.knowledge_frontier + tech_deltas[i]).clamp(0.0, 1.0);
        
        z.state.cultural.tradition_rigidity = (z.state.cultural.tradition_rigidity + culture_deltas[i].tradition_rigidity).clamp(0.0, 1.0);
        z.state.cultural.innovation_openness = (z.state.cultural.innovation_openness + culture_deltas[i].innovation_openness).clamp(0.0, 1.0);
        z.state.cultural.collective_trust = (z.state.cultural.collective_trust + culture_deltas[i].collective_trust).clamp(0.0, 1.0);
        z.state.cultural.violence_tolerance = (z.state.cultural.violence_tolerance + culture_deltas[i].violence_tolerance).clamp(0.0, 1.0);
        z.state.cultural.institutional_respect = (z.state.cultural.institutional_respect + culture_deltas[i].institutional_respect).clamp(0.0, 1.0);
        z.state.cultural.myth_belief = (z.state.cultural.myth_belief + culture_deltas[i].myth_belief).clamp(0.0, 1.0);

        // Không decay Φ: nó là đại lượng phái sinh, được ℒ tính lại từ đầu mỗi tick
        // (xem systems/local_update.rs "Civilization Field Genesis"). Nhân hệ số bảo tồn
        // ở đây từng làm giá trị xuất ra API thấp hơn công thức ~60%.

        z.state.civ_fields.survival = (z.state.civ_fields.survival + civ_field_deltas[i].survival).clamp(0.0, 1.0);
        z.state.civ_fields.reproduction = (z.state.civ_fields.reproduction + civ_field_deltas[i].reproduction).clamp(0.0, 1.0);
        z.state.civ_fields.wealth = (z.state.civ_fields.wealth + civ_field_deltas[i].wealth).clamp(0.0, 1.0);
        z.state.civ_fields.power = (z.state.civ_fields.power + civ_field_deltas[i].power).clamp(0.0, 1.0);
        z.state.civ_fields.knowledge = (z.state.civ_fields.knowledge + civ_field_deltas[i].knowledge).clamp(0.0, 1.0);
        z.state.civ_fields.meaning = (z.state.civ_fields.meaning + civ_field_deltas[i].meaning).clamp(0.0, 1.0);
        z.state.civ_fields.status = (z.state.civ_fields.status + civ_field_deltas[i].status).clamp(0.0, 1.0);
        z.state.civ_fields.belonging = (z.state.civ_fields.belonging + civ_field_deltas[i].belonging).clamp(0.0, 1.0);

        z.state.population_proxy = (z.state.population_proxy + population_deltas[i]).clamp(0.0, 1.0);
        if z.state.wealth_proxy < 1e-9 {
            z.state.wealth_proxy = effective_wealth[i];
        }
        z.state.wealth_proxy = (z.state.wealth_proxy + trade_deltas[i]).clamp(0.0, 1.0);
    }
}

fn phase_diffusion_factor(phase: CascadePhase) -> Fix {
    match phase {
        CascadePhase::Normal => constants::PHASE_DIFFUSION_NORMAL,
        CascadePhase::Famine => constants::PHASE_DIFFUSION_FAMINE,
        CascadePhase::Riots => constants::PHASE_DIFFUSION_RIOTS,
        CascadePhase::Collapse => constants::PHASE_DIFFUSION_COLLAPSE,
    }
}

#[cfg(test)]
mod tests {
    use crate::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

    /// Một zone cô lập (không láng giềng) không có số hạng khuếch tán,
    /// nên Φ sau tick phải khớp ĐÚNG công thức sinh trong local_update.
    #[test]
    fn test_isolated_zone_civ_fields_match_genesis_formula() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut state = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.entropy = 0.25;
        z.embodied_knowledge = 0.3;
        z.knowledge_frontier = 0.2;
        z.update_material_stress();
        state.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });

        state.tick(&world, None);

        let s = &state.zones[0].state;
        let x = s.structured_mass / (s.base_mass + 1e-6);
        let expected_survival = (x * 0.4 + (1.0 - s.entropy) * 0.6).clamp(0.0, 1.0);

        // Dung sai 1e-4 chứ không phải 1e-9: sau P1 Task 4, bùng nổ trí tuệ kích hoạt
        // TRƠN nên zone dưới ngưỡng cũ 0.6 vẫn nhận một boost nhỏ, và boost đó giảm
        // entropy SAU KHI ℒ đã tính Φ từ entropy trước đó. Sai khác đo được là ~2.3e-7.
        // Test này vẫn giữ nguyên sức phân biệt: nếu decay 0.4 quay lại, survival tụt
        // từ 0.607 xuống 0.243 — lệch 0.36, lớn hơn dung sai này ba bậc nghìn lần.
        assert!(
            (s.civ_fields.survival - expected_survival).abs() < 1e-4,
            "survival = {} nhưng công thức cho {} — vẫn còn decay 0.4",
            s.civ_fields.survival, expected_survival
        );
    }

    /// Φ không được teo dần khi trạng thái vật chất đứng yên.
    #[test]
    fn test_civ_fields_do_not_decay_over_ticks() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut state = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.entropy = 0.25;
        z.update_material_stress();
        state.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });

        state.tick(&world, None);
        let after_first = state.zones[0].state.civ_fields.survival;
        for _ in 0..10 {
            state.tick(&world, None);
        }
        let after_ten = state.zones[0].state.civ_fields.survival;

        assert!(
            (after_ten - after_first).abs() < 0.05,
            "survival trôi từ {} xuống {} — vẫn đang bị nhân hệ số bảo tồn",
            after_first, after_ten
        );
    }

    /// Khuếch tán vẫn phải hoạt động: zone Φ thấp cạnh zone Φ cao phải được kéo lên.
    #[test]
    fn test_civ_field_diffusion_still_works() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut state = UniverseState::new(1);

        let mut hi = ZoneState::new(100.0);
        hi.structured_mass = 90.0;
        hi.entropy = 0.05;
        hi.update_material_stress();

        let mut lo = ZoneState::new(100.0);
        lo.structured_mass = 5.0;
        lo.entropy = 0.8;
        lo.update_material_stress();

        state.zones.push(ZoneStateSerial { id: 0, state: hi, neighbors: vec![1] });
        state.zones.push(ZoneStateSerial { id: 1, state: lo, neighbors: vec![0] });

        state.tick(&world, None);

        assert!(
            state.zones[0].state.civ_fields.survival > state.zones[1].state.civ_fields.survival,
            "zone giàu phải vẫn cao hơn zone nghèo sau khuếch tán"
        );
    }
}
