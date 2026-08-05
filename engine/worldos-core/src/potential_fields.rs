use crate::types::*;

pub struct PotentialFieldEngine {
    pub decay: Fix,
    pub diffusion_rate: Fix,
}

impl PotentialFieldEngine {
    pub fn new() -> Self {
        Self {
            decay: 0.97,            // Matching PHP PotentialFieldEngine::DECAY
            diffusion_rate: 0.1,    // Matching PHP PotentialFieldEngine::DIFFUSION_RATE
        }
    }

    pub fn update(&self, universe: &mut UniverseState) {
        let num_zones = universe.zones.len();
        if num_zones == 0 { return; }

        let mut next_pressures = vec![ZonePressures::default(); num_zones];

        // 1. Decay + số hạng nguồn dẫn từ trạng thái zone.
        // Không có nguồn thì Σ P_i → 0 theo 0.97^t (≈ 0.0009 sau 230 tick) và mọi
        // trường áp lực chết vĩnh viễn — xem WORLDOS_MATHEMATICAL_MODEL.md §4.3.
        for i in 0..num_zones {
            let z = &universe.zones[i];
            let s = &z.state;
            let current = &s.pressures;
            let g = crate::constants::PRESSURE_SOURCE_GAIN;

            // Mỗi tín hiệu ∈ [0, 0.5] để trạng thái ổn định P* = 2*signal ∈ [0, 1].
            let sig_war = (s.material_stress * 0.3 + s.trauma * 0.2) * 0.5;
            let sig_econ = ((1.0 - s.wealth_proxy) * 0.3 + s.material_stress * 0.2) * 0.5;
            let sig_relig = (s.cultural.myth_belief * 0.35 + s.trauma * 0.15) * 0.5;
            let sig_migr = (s.population_proxy * 0.3 + s.material_stress * 0.2) * 0.5;
            let sig_innov =
                (s.cultural.innovation_openness * 0.3 + s.knowledge_frontier * 0.2) * 0.5;

            next_pressures[i].war = current.war * self.decay + g * sig_war;
            next_pressures[i].economic = current.economic * self.decay + g * sig_econ;
            next_pressures[i].religious = current.religious * self.decay + g * sig_relig;
            next_pressures[i].migration = current.migration * self.decay + g * sig_migr;
            next_pressures[i].innovation = current.innovation * self.decay + g * sig_innov;
        }

        // 2. Diffusion (Phase 3 style)
        let zone_map: std::collections::HashMap<u32, usize> = universe.zones.iter().enumerate().map(|(idx, z)| (z.id, idx)).collect();

        let mut diffusion_sums = vec![ZonePressures::default(); num_zones];
        for i in 0..num_zones {
            let zone = &universe.zones[i];
            let neighbors = &zone.neighbors;
            if neighbors.is_empty() { continue; }

            for &neighbor_id in neighbors {
                if let Some(&j) = zone_map.get(&neighbor_id) {
                    let neighbor_p = &universe.zones[j].state.pressures;
                    let self_p = &universe.zones[i].state.pressures;

                    diffusion_sums[i].war += neighbor_p.war - self_p.war;
                    diffusion_sums[i].economic += neighbor_p.economic - self_p.economic;
                    diffusion_sums[i].religious += neighbor_p.religious - self_p.religious;
                    diffusion_sums[i].migration += neighbor_p.migration - self_p.migration;
                    diffusion_sums[i].innovation += neighbor_p.innovation - self_p.innovation;
                }
            }

            let n_len = neighbors.len() as f64;
            if n_len < 1e-9 { continue; }
            let next = &mut next_pressures[i];
            let diff = &diffusion_sums[i];

            next.war += (diff.war / n_len) * self.diffusion_rate;
            next.economic += (diff.economic / n_len) * self.diffusion_rate;
            next.religious += (diff.religious / n_len) * self.diffusion_rate;
            next.migration += (diff.migration / n_len) * self.diffusion_rate;
            next.innovation += (diff.innovation / n_len) * self.diffusion_rate;
        }

        // 3. Apply and Clamp
        for i in 0..num_zones {
            universe.zones[i].state.pressures = next_pressures[i].clone();
            universe.zones[i].state.pressures.clamp_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{UniverseState, ZoneState, ZoneStateSerial};

    fn stressed_universe() -> UniverseState {
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.material_stress = 0.8;
        z.trauma = 0.6;
        z.wealth_proxy = 0.9;
        z.population_proxy = 0.7;
        z.knowledge_frontier = 0.8;
        z.cultural.violence_tolerance = 0.7;
        z.cultural.myth_belief = 0.8;
        z.cultural.innovation_openness = 0.9;
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        s
    }

    /// HỒI QUY phát hiện #6: áp lực không được teo về 0.
    #[test]
    fn test_pressures_reach_a_nonzero_steady_state() {
        let engine = PotentialFieldEngine::new();
        let mut s = stressed_universe();
        for _ in 0..500 {
            engine.update(&mut s);
        }
        let p = &s.zones[0].state.pressures;
        assert!(p.war > 0.01, "war teo về {}", p.war);
        assert!(p.economic > 0.01, "economic teo về {}", p.economic);
        assert!(p.religious > 0.01, "religious teo về {}", p.religious);
        assert!(p.migration > 0.01, "migration teo về {}", p.migration);
        assert!(p.innovation > 0.01, "innovation teo về {}", p.innovation);
    }

    /// Zone bình yên phải có áp lực thấp — nguồn phải phụ thuộc trạng thái.
    #[test]
    fn test_calm_zone_has_low_pressure() {
        let engine = PotentialFieldEngine::new();
        let mut s = UniverseState::new(1);
        s.zones.push(ZoneStateSerial {
            id: 0,
            state: ZoneState::new(100.0), // mọi thứ bằng 0
            neighbors: vec![],
        });
        for _ in 0..500 {
            engine.update(&mut s);
        }
        assert!(
            s.zones[0].state.pressures.war < 0.05,
            "zone bình yên vẫn có war = {}", s.zones[0].state.pressures.war
        );
    }

    /// Áp lực vẫn bị chặn trong [0, 1].
    #[test]
    fn test_pressures_stay_bounded() {
        let engine = PotentialFieldEngine::new();
        let mut s = stressed_universe();
        // đẩy mọi đầu vào lên cực đại
        {
            let z = &mut s.zones[0].state;
            z.material_stress = 1.0;
            z.trauma = 1.0;
            z.wealth_proxy = 1.0;
            z.population_proxy = 1.0;
            z.knowledge_frontier = 1.0;
            z.cultural.violence_tolerance = 1.0;
            z.cultural.myth_belief = 1.0;
            z.cultural.innovation_openness = 1.0;
        }
        for _ in 0..1000 {
            engine.update(&mut s);
        }
        let p = &s.zones[0].state.pressures;
        for (name, v) in [
            ("war", p.war), ("economic", p.economic), ("religious", p.religious),
            ("migration", p.migration), ("innovation", p.innovation),
        ] {
            assert!((0.0..=1.0).contains(&v), "{} = {} ngoài [0,1]", name, v);
        }
    }
}
