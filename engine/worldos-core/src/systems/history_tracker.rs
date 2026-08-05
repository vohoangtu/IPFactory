use crate::rng::{
    rng, rng_bernoulli, STREAM_ARTIFACT, STREAM_ARTIFACT_MASS, STREAM_CELEBRITY_RULER,
    STREAM_CELEBRITY_THINKER, STREAM_ENTITY_ID, STREAM_HISTORY_COLLAPSE, STREAM_HISTORY_GOLDEN_AGE,
};
use crate::types::*;

/// Evaluates state to emit spontaneous Raw Items
/// E.g. Epoch Shifts, new Celebrities, new Artifacts based on zone pressures and thresholds.
///
/// Mọi lần rút đều tất định theo `(world_seed, tick, zone_id, stream)`. Trước đây hàm này
/// dùng `rand::thread_rng()`, khiến kernel không tái lập được: hai vũ trụ cùng seed cho
/// lịch sử khác nhau, và `test_snapshot_reproducibility` đỏ ~1/10 lần chạy.
pub fn run(state: &mut UniverseState, world_seed: u64) {
    let tick = state.tick;

    // Clear out old pendings (they should be consumed by callers each tick)
    state.pending_history_events.clear();
    state.pending_celebrities.clear();
    state.pending_artifacts.clear();

    for zone_serial in &state.zones {
        let z = &zone_serial.state;
        let zid = zone_serial.id;
        let entity = zid as u64;

        // 1. Check for History Events
        if z.trauma > 0.9 && rng_bernoulli(world_seed, tick, entity, STREAM_HISTORY_COLLAPSE, 0.1) {
            state.pending_history_events.push(HistoricalEventRaw {
                tick,
                zone_id: zid,
                event_type: "collapse".to_string(),
                impact_score: z.trauma as f64,
                trigger_data: serde_json::json!({"trauma": z.trauma}),
            });
        }

        if z.knowledge_frontier > 0.8
            && rng_bernoulli(world_seed, tick, entity, STREAM_HISTORY_GOLDEN_AGE, 0.05)
        {
            state.pending_history_events.push(HistoricalEventRaw {
                tick,
                zone_id: zid,
                event_type: "golden_age".to_string(),
                impact_score: z.knowledge_frontier as f64,
                trigger_data: serde_json::json!({"knowledge": z.knowledge_frontier}),
            });
        }

        // 2. Discover Celebrities
        if z.cultural.innovation_openness > 0.85
            && rng_bernoulli(world_seed, tick, entity, STREAM_CELEBRITY_THINKER, 0.02)
        {
            state.pending_celebrities.push(CelebrityRaw {
                id: rng(world_seed, tick, entity, STREAM_ENTITY_ID),
                zone_id: zid,
                fame: 0.8,
                vocation: "Architect of Thought".to_string(),
                origin_tick: tick,
            });
        }
        if z.civ_fields.power > 0.8
            && rng_bernoulli(world_seed, tick, entity, STREAM_CELEBRITY_RULER, 0.02)
        {
            state.pending_celebrities.push(CelebrityRaw {
                // entity lệch để hai danh nhân cùng tick cùng zone không trùng ID
                id: rng(world_seed, tick, entity ^ 0xC0FFEE, STREAM_ENTITY_ID),
                zone_id: zid,
                fame: 0.9,
                vocation: "Supreme Ruler".to_string(),
                origin_tick: tick,
            });
        }

        // 3. Discover Artifacts
        if z.free_energy > 50.0
            && z.embodied_knowledge > 0.7
            && rng_bernoulli(world_seed, tick, entity, STREAM_ARTIFACT, 0.01)
        {
            let mass_u = crate::rng::rng_unit(world_seed, tick, entity, STREAM_ARTIFACT_MASS);
            state.pending_artifacts.push(ArtifactRaw {
                id: rng(world_seed, tick, entity ^ 0xBEEF, STREAM_ENTITY_ID),
                zone_id: zid,
                // giữ nguyên dải cũ rng.gen_range(1.0..5.0)
                mass: 1.0 + mass_u * 4.0,
                knowledge_encoded: z.embodied_knowledge as f64,
                origin_tick: tick,
            });
        }
    }
}
