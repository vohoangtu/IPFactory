//! Benchmark nằm ngoài `src/` vì lưới no-nondeterminism cấm `Instant::now` trong kernel.

use std::time::Instant;

use worldos_core::opinion::{degroot_step, SocialEdge};

#[test]
fn ten_thousand_actors_finish_one_degroot_step() {
    let n = 10_000usize;
    let values = vec![0.5; n];
    let edges: Vec<SocialEdge> = (0..n as u64)
        .map(|id| SocialEdge { source: id, target: (id + 1) % (n as u64), weight: 1.0 })
        .collect();
    let started = Instant::now();
    let next = degroot_step(&values, &edges, |id| Some(id as usize));
    assert_eq!(next.len(), n);
    assert!(started.elapsed().as_secs() < 5, "10k step took {:?}", started.elapsed());
}
