use crate::worldos::simulation::BeliefDefinition;
use worldos_core::agent::TRAIT_COUNT;

/// Social contagion configuration for belief propagation.
pub struct ContagionConfig {
    /// Strength of peer influence (0.0 = no contagion, 0.3 = strong).
    pub influence_strength: f32,
    /// Minimum trait similarity (0.0–1.0) required for contagion to apply.
    pub similarity_threshold: f32,
}

impl Default for ContagionConfig {
    fn default() -> Self {
        Self {
            influence_strength: 0.1,
            similarity_threshold: 0.2,
        }
    }
}

pub struct BeliefEngine {
    definitions: Vec<BeliefDefinition>,
}

impl BeliefEngine {
    pub fn new(definitions: Vec<BeliefDefinition>) -> Self {
        Self { definitions }
    }

    /// Cập nhật alignment cho toàn bộ batch actor.
    ///
    /// Hai thành phần:
    /// 1. **Psychological fit** — trait của actor khớp trọng số của niềm tin tới đâu.
    /// 2. **Social contagion** — kéo về trung bình có trọng số của các peer **kề trên
    ///    đồ thị xã hội**. Bản cũ so mọi cặp actor (`O(A²)`, không chạy nổi ở 10⁶ actor)
    ///    và trên thực tế bị vô hiệu vì luôn được gọi với `actor_count = 1`.
    pub fn update_all(
        &self,
        trait_matrix: &[f32],
        current_alignments: &[f32],
        actor_count: usize,
        social_graph: &[crate::worldos::simulation::SocialEdge],
        config: &ContagionConfig,
    ) -> Vec<f32> {
        let belief_count = self.definitions.len();
        if belief_count == 0 || actor_count == 0 {
            return vec![];
        }
        debug_assert_eq!(
            trait_matrix.len(),
            actor_count * TRAIT_COUNT,
            "trait_matrix phải dài actor_count * {}; nhận len={} với actor_count={}",
            TRAIT_COUNT, trait_matrix.len(), actor_count,
        );

        // ── 1. Gom peer theo cạnh: O(|E|) ────────────────────────────────
        // peer_sum[i][j] = Σ sim(i,p) * alignment[p][j] ; peer_w[i] = Σ sim(i,p)
        let mut peer_sum = vec![0.0f32; actor_count * belief_count];
        let mut peer_w = vec![0.0f32; actor_count];

        for e in social_graph {
            let (a, b) = (e.source_id as usize, e.target_id as usize);
            if a >= actor_count || b >= actor_count || a == b {
                continue;
            }
            let sim = cosine_similarity(trait_matrix, a, b);
            if sim < config.similarity_threshold {
                continue;
            }
            let w = sim * e.weight.max(0.0);
            if w <= 0.0 {
                continue;
            }
            for j in 0..belief_count {
                peer_sum[a * belief_count + j] += w * alignment_at(current_alignments, b, belief_count, j);
                peer_sum[b * belief_count + j] += w * alignment_at(current_alignments, a, belief_count, j);
            }
            peer_w[a] += w;
            peer_w[b] += w;
        }

        // ── 2. Áp fit + contagion ────────────────────────────────────────
        let mut out = vec![0.0f32; actor_count * belief_count];
        for i in 0..actor_count {
            let actor_traits = &trait_matrix[i * TRAIT_COUNT..(i + 1) * TRAIT_COUNT];
            for (j, belief) in self.definitions.iter().enumerate() {
                let idx = i * belief_count + j;
                let current = alignment_at(current_alignments, i, belief_count, j);

                let mut fit = 0.0f32;
                for k in 0..TRAIT_COUNT {
                    let weight = belief.trait_weights.get(k).copied().unwrap_or(0.0);
                    let tv = actor_traits.get(k).copied().unwrap_or(0.5);
                    fit += weight * (tv - 0.5);
                }
                let fit_delta = (fit * 0.01).clamp(-0.05, 0.05);

                let contagion = if peer_w[i] > 0.0 && config.influence_strength > 0.0 {
                    let peer_avg = peer_sum[idx] / peer_w[i];
                    ((peer_avg - current) * config.influence_strength).clamp(-0.05, 0.05)
                } else {
                    0.0
                };

                out[idx] = (current + fit_delta + contagion).clamp(0.0, 1.0);
            }
        }

        out
    }
}

/// Đọc alignment của (actor, belief) an toàn biên.
///
/// `belief_definitions` và `belief_alignments` là hai field độc lập của
/// ProcessActorsSoaRequest: không có gì bắt buộc mảng alignment phải dài đúng
/// `actor_count * definitions.len()`. Index thẳng làm sập server gRPC khi client gửi
/// mảng ngắn — cùng loại lỗi với bound-check đã vá ở P0-5. Thiếu dữ liệu = 0.0.
fn alignment_at(alignments: &[f32], actor: usize, belief_count: usize, belief: usize) -> f32 {
    alignments.get(actor * belief_count + belief).copied().unwrap_or(0.0)
}

/// Cosine similarity giữa trait vector của hai actor, cắt về `[0, 1]`.
fn cosine_similarity(trait_matrix: &[f32], a: usize, b: usize) -> f32 {
    let ta = &trait_matrix[a * TRAIT_COUNT..(a + 1) * TRAIT_COUNT];
    let tb = &trait_matrix[b * TRAIT_COUNT..(b + 1) * TRAIT_COUNT];
    let mut dot = 0.0f32;
    let mut na = 0.0f32;
    let mut nb = 0.0f32;
    for k in 0..TRAIT_COUNT {
        let (x, y) = (ta[k], tb[k]);
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    let denom = (na.sqrt() * nb.sqrt()).max(1e-6);
    (dot / denom).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldos::simulation::{BeliefDefinition, SocialEdge};

    fn one_belief() -> Vec<BeliefDefinition> {
        vec![BeliefDefinition {
            trait_weights: vec![0.0; TRAIT_COUNT],
            ..Default::default()
        }]
    }

    fn edge(a: i32, b: i32, w: f32) -> SocialEdge {
        SocialEdge { source_id: a, target_id: b, weight: w, ..Default::default() }
    }

    /// Lây lan phải thực sự xảy ra: actor có alignment thấp, nối với actor
    /// alignment cao, phải được kéo lên.
    #[test]
    fn test_contagion_pulls_toward_connected_peer() {
        let engine = BeliefEngine::new(one_belief());
        let traits = vec![0.5f32; 2 * TRAIT_COUNT];
        let alignments = vec![0.0f32, 1.0f32]; // actor 0 thấp, actor 1 cao
        let graph = vec![edge(0, 1, 1.0), edge(1, 0, 1.0)];

        let out = engine.update_all(&traits, &alignments, 2, &graph, &ContagionConfig::default());

        assert!(out[0] > 0.0, "actor 0 phải bị kéo lên, nhận {}", out[0]);
        assert!(out[1] < 1.0, "actor 1 phải bị kéo xuống, nhận {}", out[1]);
    }

    /// Actor không có cạnh xã hội thì chỉ chịu psychological fit, không chịu lây lan.
    #[test]
    fn test_isolated_actor_gets_no_contagion() {
        let engine = BeliefEngine::new(one_belief());
        let traits = vec![0.5f32; 2 * TRAIT_COUNT];
        let alignments = vec![0.2f32, 0.9f32];
        let graph: Vec<SocialEdge> = vec![]; // không cạnh nào

        let out = engine.update_all(&traits, &alignments, 2, &graph, &ContagionConfig::default());

        // trait_weights toàn 0 → fit_delta = 0 → alignment không đổi
        assert!((out[0] - 0.2).abs() < 1e-6, "actor cô lập không được đổi: {}", out[0]);
    }

    /// Ngưỡng tương đồng phải có tác dụng: peer quá khác thì không lây.
    #[test]
    fn test_similarity_threshold_blocks_dissimilar_peers() {
        let engine = BeliefEngine::new(one_belief());
        let mut traits = vec![0.0f32; 2 * TRAIT_COUNT];
        // actor 0 dồn hết vào chiều 0; actor 1 dồn hết vào chiều 1 → cosine = 0
        traits[0] = 1.0;
        traits[TRAIT_COUNT + 1] = 1.0;
        let alignments = vec![0.0f32, 1.0f32];
        let graph = vec![edge(0, 1, 1.0)];
        let config = ContagionConfig { influence_strength: 0.5, similarity_threshold: 0.5 };

        let out = engine.update_all(&traits, &alignments, 2, &graph, &config);

        assert!((out[0] - 0.0).abs() < 1e-6, "peer không tương đồng vẫn lây: {}", out[0]);
    }

    /// `belief_definitions` và `belief_alignments` là hai field độc lập của
    /// ProcessActorsSoaRequest — không có gì ràng buộc
    /// `alignments.len() == actor_count * definitions.len()`. Mảng ngắn không được
    /// làm sập server gRPC (cùng loại lỗi với bound-check ở P0-5).
    #[test]
    fn test_short_alignment_array_does_not_panic() {
        let engine = BeliefEngine::new(one_belief());
        let traits = vec![0.5f32; 2 * TRAIT_COUNT];
        let alignments = vec![0.3f32]; // đáng lẽ phải dài 2, chỉ có 1
        let graph = vec![edge(0, 1, 1.0)];

        let out = engine.update_all(&traits, &alignments, 2, &graph, &ContagionConfig::default());

        assert_eq!(out.len(), 2, "vẫn phải trả đủ actor_count * belief_count phần tử");
        assert!((0.0..=1.0).contains(&out[1]), "actor thiếu dữ liệu phải nhận giá trị hợp lệ");
    }

    /// Kết quả bị chặn trong [0, 1].
    #[test]
    fn test_alignments_stay_bounded() {
        let engine = BeliefEngine::new(one_belief());
        let traits = vec![0.9f32; 3 * TRAIT_COUNT];
        let alignments = vec![1.0f32, 1.0f32, 1.0f32];
        let graph = vec![edge(0, 1, 5.0), edge(1, 2, 5.0), edge(2, 0, 5.0)];

        let out = engine.update_all(&traits, &alignments, 3, &graph, &ContagionConfig::default());

        for (i, v) in out.iter().enumerate() {
            assert!((0.0..=1.0).contains(v), "actor {}: {} ngoài [0,1]", i, v);
        }
    }
}
