//! Benchmark nằm ngoài `src/` vì lưới no-nondeterminism cấm `Instant::now` trong kernel.

use std::time::Instant;

use worldos_core::opinion::{
    degroot_step, hegselmann_krause_graph, hegselmann_krause_step, independent_cascade, SocialEdge,
};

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

#[test]
fn forty_thousand_actors_finish_hk_and_cascade_within_a_second() {
    let n = 40_000usize;
    let values: Vec<f64> = (0..n).map(|idx| (idx % 100) as f64 / 100.0).collect();
    let started = Instant::now();
    let next = hegselmann_krause_step(&values, 0.05);
    assert_eq!(next.len(), n);
    assert!(started.elapsed().as_secs() < 1, "40k HK took {:?}", started.elapsed());

    let ids: Vec<u64> = (0..n as u64).collect();
    let edges: Vec<SocialEdge> = (0..n as u64)
        .flat_map(|id| {
            [1u64, 2, 3].into_iter().map(move |hop| SocialEdge {
                source: id,
                target: (id + hop) % (n as u64),
                weight: 1.0,
            })
        })
        .collect();
    let started = Instant::now();
    let hit = independent_cascade(&ids, &[0], &edges, 0.2, 42, 7);
    let _ = hit;
    assert!(started.elapsed().as_secs() < 1, "40k IC took {:?}", started.elapsed());

    let started = Instant::now();
    let graph = hegselmann_krause_graph(&values, &ids, &edges, 0.2);
    assert_eq!(graph.len(), n);
    assert!(started.elapsed().as_secs() < 1, "40k graph HK took {:?}", started.elapsed());
}
