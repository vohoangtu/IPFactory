//! Động lực ý kiến trên đồ thị actor.
//!
//! Công thức lấy từ bài báo, không lấy mã NDlib hay MiroFish:
//! - DeGroot, "Reaching a Consensus", JASA 1974: `x ← W x` với `W` hàng-ngẫu nhiên.
//! - Hegselmann–Krause, "Opinion Dynamics and Bounded Confidence", JASSS 2002.
//! - Kempe, Kleinberg, Tardos, "Maximizing the Spread of Influence", KDD 2003 (Independent Cascade).
//!
//! Phase này không được gọi từ `run_all_systems`. Advance của kernel giữ nguyên.
//! RNG là `splitmix64(seed, tick, cạnh)` nên cùng seed cho cùng một cascade.

use crate::rng::splitmix64;

#[derive(Clone, Debug, PartialEq)]
pub struct SocialEdge {
    pub source: u64,
    pub target: u64,
    pub weight: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpinionModel {
    DeGroot,
    HegselmannKrause,
    IndependentCascade,
}

pub fn parse_model(name: &str) -> Option<OpinionModel> {
    match name {
        "degroot" => Some(OpinionModel::DeGroot),
        "hegselmann_krause" | "hk" => Some(OpinionModel::HegselmannKrause),
        "independent_cascade" | "ic" => Some(OpinionModel::IndependentCascade),
        _ => None,
    }
}

/// Một bước DeGroot. Mỗi đỉnh giữ trọng số bản thân 1, rồi chuẩn hóa theo hàng.
pub fn degroot_step(values: &[f64], edges: &[SocialEdge], index_of: impl Fn(u64) -> Option<usize>) -> Vec<f64> {
    let n = values.len();
    let mut acc = values.to_vec();
    let mut mass = vec![1.0; n];
    for edge in edges {
        let Some(from) = index_of(edge.source) else { continue };
        let Some(to) = index_of(edge.target) else { continue };
        if from == to {
            continue;
        }
        let weight = edge.weight.abs().max(1e-9);
        acc[from] += weight * values[to];
        mass[from] += weight;
        acc[to] += weight * values[from];
        mass[to] += weight;
    }
    acc.iter().zip(mass).map(|(sum, scale)| (sum / scale).clamp(0.0, 1.0)).collect()
}

/// Một bước Hegselmann–Krause. Chỉ lấy trung bình các ý kiến trong khoảng `epsilon`.
pub fn hegselmann_krause_step(values: &[f64], epsilon: f64) -> Vec<f64> {
    let bound = epsilon.abs();
    values
        .iter()
        .map(|mine| {
            let mut sum = 0.0;
            let mut count = 0.0;
            for other in values {
                if (mine - other).abs() <= bound {
                    sum += other;
                    count += 1.0;
                }
            }
            if count == 0.0 { *mine } else { sum / count }
        })
        .collect()
}

/// Independent Cascade. Mỗi cạnh chỉ được thử một lần, khi nguồn vừa được kích hoạt.
/// Xác suất cạnh là `probability * clamp(weight, 0, 1)`.
pub fn independent_cascade(
    node_ids: &[u64],
    seeds: &[u64],
    edges: &[SocialEdge],
    probability: f64,
    seed: u64,
    tick: u64,
) -> Vec<u64> {
    let mut active: Vec<u64> = seeds.iter().copied().filter(|id| node_ids.contains(id)).collect();
    active.sort_unstable();
    active.dedup();
    let mut fresh = active.clone();
    let mut activated = Vec::new();
    while !fresh.is_empty() {
        fresh.sort_unstable();
        let wave = fresh;
        fresh = Vec::new();
        for source in wave {
            let mut targets: Vec<(u64, f64)> = edges
                .iter()
                .filter(|edge| edge.source == source || edge.target == source)
                .map(|edge| {
                    let other = if edge.source == source { edge.target } else { edge.source };
                    (other, edge.weight.abs().clamp(0.0, 1.0))
                })
                .filter(|(other, _)| node_ids.contains(other) && !active.contains(other) && !fresh.contains(other))
                .collect();
            targets.sort_by_key(|(id, _)| *id);
            targets.dedup_by_key(|(id, _)| *id);
            for (target, weight) in targets {
                let draw = unit(seed, tick, source, target);
                if draw < probability.clamp(0.0, 1.0) * weight {
                    active.push(target);
                    fresh.push(target);
                    activated.push(target);
                }
            }
        }
    }
    activated.sort_unstable();
    activated
}

pub fn polarization(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / values.len() as f64
}

pub fn unit(seed: u64, tick: u64, source: u64, target: u64) -> f64 {
    let mixed = splitmix64(
        seed ^ tick.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ source.wrapping_mul(0xBF58_476D_1CE4_E5B9)
            ^ target.wrapping_mul(0x94D0_49BB_1331_11EB),
    );
    (mixed >> 11) as f64 / ((1u64 << 53) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line() -> (Vec<u64>, Vec<SocialEdge>) {
        (
            vec![1, 2, 3],
            vec![
                SocialEdge { source: 1, target: 2, weight: 1.0 },
                SocialEdge { source: 2, target: 3, weight: 1.0 },
            ],
        )
    }

    #[test]
    fn degroot_converges_on_a_connected_graph() {
        let (ids, edges) = line();
        let mut values = vec![0.0, 0.5, 1.0];
        for _ in 0..80 {
            values = degroot_step(&values, &edges, |id| ids.iter().position(|item| *item == id));
        }
        let low = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let high = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        assert!(high - low < 1e-3, "{values:?}");
    }

    #[test]
    fn hk_small_epsilon_keeps_two_clusters() {
        let mut values = vec![0.0, 0.05, 0.9, 0.95];
        for _ in 0..10 {
            values = hegselmann_krause_step(&values, 0.2);
        }
        assert!(values[0] < 0.2 && values[1] < 0.2, "{values:?}");
        assert!(values[2] > 0.8 && values[3] > 0.8, "{values:?}");
        assert!(values[2] - values[1] > 0.5);
    }

    #[test]
    fn independent_cascade_repeats_for_the_same_seed() {
        let ids = vec![1, 2, 3, 4];
        let edges = vec![
            SocialEdge { source: 1, target: 2, weight: 1.0 },
            SocialEdge { source: 1, target: 3, weight: 1.0 },
            SocialEdge { source: 3, target: 4, weight: 1.0 },
        ];
        let first = independent_cascade(&ids, &[1], &edges, 0.5, 42, 3);
        let second = independent_cascade(&ids, &[1], &edges, 0.5, 42, 3);
        assert_eq!(first, second);
        let certain = independent_cascade(&ids, &[1], &edges, 1.0, 42, 3);
        assert_eq!(certain, vec![2, 3, 4]);
        let none = independent_cascade(&ids, &[1], &edges, 0.0, 42, 3);
        assert!(none.is_empty());
    }

    #[test]
    fn ten_thousand_actors_finish_one_degroot_step() {
        let n = 10_000usize;
        let values = vec![0.5; n];
        let edges: Vec<SocialEdge> = (0..n as u64)
            .map(|id| SocialEdge { source: id, target: (id + 1) % n as u64, weight: 1.0 })
            .collect();
        let started = std::time::Instant::now();
        let next = degroot_step(&values, &edges, |id| Some(id as usize));
        assert_eq!(next.len(), n);
        assert!(started.elapsed().as_secs() < 5, "10k step took {:?}", started.elapsed());
    }
}
