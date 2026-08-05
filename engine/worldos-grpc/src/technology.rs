use crate::worldos::simulation::TechnologyDefinition;
use worldos_core::rng::{rng_bernoulli, STREAM_ACTOR_TECH_DISCOVERY};

pub struct TechnologyEngine {
    definitions: Vec<TechnologyDefinition>,
}

impl TechnologyEngine {
    pub fn new(definitions: Vec<TechnologyDefinition>) -> Self {
        Self { definitions }
    }

    /// Process technology discovery and propagation.
    ///
    /// `world_seed` + `tick` + `actor_ids` thay cho `rand::random` để giữ tính tái lập
    /// khi chạy song song bằng rayon.
    #[allow(clippy::too_many_arguments)]
    pub fn process_step(
        &self,
        world_seed: u64,
        tick: u64,
        actor_count: usize,
        trait_matrix: &[f32], // [ActorCount * 17]
        current_tech_levels: &[f32], // [ActorCount * TechCount]
        belief_alignments: &[f32], // [ActorCount * BeliefCount]
        social_graph: &[crate::worldos::simulation::SocialEdge],
        actor_ids: &[u64],
    ) -> Vec<f32> {
        let tech_count = self.definitions.len();
        if tech_count == 0 {
            return vec![];
        }

        // entity phải là định danh bền vững (actor_id), không bao giờ là chỉ số mảng —
        // đây là bất biến của caller (run_process_actors_soa truyền ids có cùng độ dài
        // với actor_count). Trước đây có fallback âm thầm `unwrap_or(i as u64)` khi
        // actor_ids ngắn hơn actor_count, khiến chỉ số mảng bị dùng làm entity mà không
        // ai biết — một actor_id trùng với chỉ số của actor khác sẽ lặng lẽ tương quan
        // hai stream RNG lẽ ra phải độc lập. Panic sớm và rõ ràng còn hơn im lặng sai.
        debug_assert_eq!(
            actor_ids.len(),
            actor_count,
            "actor_ids phải có đúng actor_count phần tử — entity RNG cần định danh bền vững, không phải chỉ số mảng"
        );

        let mut new_tech_levels = current_tech_levels.to_vec();

        // 1. Discovery Phase
        for i in 0..actor_count {
            let logic = trait_matrix[i * 17 + 10]; // Logic trait
            let intelligence = trait_matrix[i * 17 + 1]; // Intelligence trait (Ambition/Intellect)
            let actor_id = actor_ids[i];

            for (j, _tech) in self.definitions.iter().enumerate() {
                let current_lv = new_tech_levels[i * tech_count + j];
                if current_lv >= 1.0 { continue; }

                // Check requirements (simplified for now: just level of others)
                // In future, check tech codes in requirements array

                // Base discovery probability
                let discovery_prob = (logic * 0.1 + intelligence * 0.05) * 0.01;

                // Boost from specific beliefs (e.g. Technocracy)
                // Assume belief 1 is Technocracy (from seeder)
                let belief_boost = if belief_alignments.len() > i * 1 {
                    belief_alignments[i * 1] * 0.2 // Max +20% probability
                } else { 0.0 };

                // entity trộn actor_id với chỉ số tech để hai tech không cùng nổ một lúc.
                let entity = actor_id
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    .wrapping_add(j as u64);
                let p = (discovery_prob + belief_boost) as f64;
                if rng_bernoulli(world_seed, tick, entity, STREAM_ACTOR_TECH_DISCOVERY, p) {
                    new_tech_levels[i * tech_count + j] = (current_lv + 0.1).min(1.0);
                }
            }
        }

        // 2. Propagation Phase (Knowledge Spreads through Social Graph)
        for edge in social_graph {
            let src = edge.source_id as usize;
            let dst = edge.target_id as usize;
            
            if src < actor_count && dst < actor_count {
                for j in 0..tech_count {
                    let src_lv = new_tech_levels[src * tech_count + j];
                    let dst_lv = new_tech_levels[dst * tech_count + j];
                    
                    if src_lv > dst_lv {
                        // Spread rate proportional to social weight
                        let spread = (src_lv - dst_lv) * edge.weight * 0.05;
                        new_tech_levels[dst * tech_count + j] = (dst_lv + spread).min(1.0);
                    }
                }
            }
        }

        new_tech_levels
    }

    /// Calculate aggregate effects of technology on actor parameters
    pub fn get_metabolism_multiplier(&self, actor_index: usize, tech_levels: &[f32], tech_count: usize) -> f32 {
        let mut multiplier = 1.0;
        for (j, tech) in self.definitions.iter().enumerate() {
            let lv = tech_levels[actor_index * tech_count + j];
            if lv > 0.1 {
                // Simplified: search for "metabolism_bonus" in effects_json
                if tech.effects_json.contains("metabolism_bonus") {
                    multiplier -= lv * 0.05; // Max 5% reduction per tech
                }
            }
        }
        multiplier.max(0.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldos::simulation::SocialEdge;

    /// 50 actor, 1 tech, logic=intelligence=1.0 (discovery_prob nền = 0.0015) cộng
    /// belief_boost=0.2 (belief_alignments=1.0) → p ~= 0.2015/actor/tech. Không đổi hệ
    /// số 0.1/0.05/0.01/0.2 trong process_step — chỉ chọn traits/beliefs đủ cao để xác
    /// suất không còn vô hình.
    fn fixture() -> (usize, Vec<f32>, Vec<f32>, Vec<f32>, Vec<SocialEdge>, Vec<u64>) {
        let actor_count = 50;
        let trait_matrix = vec![1.0f32; actor_count * 17];
        let current_tech_levels = vec![0.0f32; actor_count]; // 1 tech
        let belief_alignments = vec![1.0f32; actor_count]; // 1 belief per actor
        let social_graph = vec![];
        let actor_ids: Vec<u64> = (0..actor_count as u64).collect();
        (actor_count, trait_matrix, current_tech_levels, belief_alignments, social_graph, actor_ids)
    }

    fn engine() -> TechnologyEngine {
        TechnologyEngine::new(vec![TechnologyDefinition {
            id: "t1".to_string(),
            name: "Test Tech".to_string(),
            code: "TEST".to_string(),
            requirements: vec![],
            effects_json: "{}".to_string(),
        }])
    }

    #[test]
    fn test_process_step_is_reproducible() {
        let eng = engine();
        let (count, traits, levels, beliefs, graph, ids) = fixture();
        let a = eng.process_step(4242, 5, count, &traits, &levels, &beliefs, &graph, &ids);
        let b = eng.process_step(4242, 5, count, &traits, &levels, &beliefs, &graph, &ids);
        // 9/50 actor khám phá tech ở seed=4242 (khớp kỳ vọng ~10/50 ứng với p~=0.2015).
        let discovered = a.iter().filter(|&&lv| lv > 0.0).count();
        assert!(
            discovered > 0,
            "0/{} actor khám phá tech — fixture vô nghĩa, không kiểm tra được gì",
            count
        );
        assert_eq!(a, b, "cùng seed nhưng new_tech_levels khác nhau");
    }

    #[test]
    fn test_process_step_depends_on_seed() {
        let eng = engine();
        let (count, traits, levels, beliefs, graph, ids) = fixture();
        let a = eng.process_step(1, 5, count, &traits, &levels, &beliefs, &graph, &ids);
        let b = eng.process_step(2, 5, count, &traits, &levels, &beliefs, &graph, &ids);
        assert_ne!(a, b, "đổi seed không đổi new_tech_levels — seed chưa được dùng");
    }
}
