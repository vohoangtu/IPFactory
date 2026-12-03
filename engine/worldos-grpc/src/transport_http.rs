//! HTTP transport: axum routes and JSON handlers.

use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

use crate::engine;
use crate::{KernelGenome, TrajectoryPoint, WorldConfig};

// ═══════════════════════════════════════════════════════
// Advance
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct AdvanceHttpRequest {
    pub universe_id: u64,
    pub ticks: u64,
    #[serde(default)]
    pub state_input: Option<serde_json::Value>,
    #[serde(default)]
    pub world_config: Option<AdvanceHttpWorldConfig>,
}

/// JSON shape of `world_config.genome` on the HTTP transport.
///
/// This carries all TEN genome dimensions, not five. The five-field version was the
/// production merge blocker of P2: `deployment/docker-compose.prod.yml` sets
/// `SIMULATION_ENGINE_GRPC_URL: http://engine:50052`, and `AppServiceProvider` resolves an
/// `http://` URL to `HttpSimulationEngineClient` — so THIS is the transport production
/// actually ticks through, while the gRPC path (`transport_grpc` + `engine::build_world_config`)
/// is the one that carried all ten. Dropping the last five here meant every production tick
/// ran with `entropy_sink_rate = 0` (entropy pins at the 1.0 ceiling — the exact defect this
/// branch exists to fix), `param_spread = 0` (every zone identical, undoing P1) and
/// `myth/scar_decay_per_tick = 0` (`scar_ledger` multiplies by zero, so the ledger is wiped
/// every tick — a regression against the pre-branch consts of 0.995, not a neutral default).
///
/// `#[serde(default)]` is on the CONTAINER, so a payload that omits any subset of keys —
/// a legacy universe whose `kernel_genome` column predates P2 — gets the calibrated value
/// for the missing ones. That is the same rule `GrpcRequestBuilder.php` applies with
/// `?? KernelMutationService::DEFAULT_GENOME[...]`, and the same rule
/// `worldos_core::KernelGenome`'s own serde defaults apply. One answer to "what does a
/// missing genome key mean", on every path.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AdvanceHttpKernelGenome {
    pub diffusion_rate: f64,
    pub entropy_coefficient: f64,
    pub mutation_rate: f64,
    pub attractor_gravity: f64,
    pub complexity_bonus: f64,
    pub entropy_sink_rate: f64,
    pub entropy_order_coupling: f64,
    pub param_spread: f64,
    pub myth_decay_per_tick: f64,
    pub scar_decay_per_tick: f64,
}

impl Default for AdvanceHttpKernelGenome {
    /// Derived from the kernel, never re-typed. The previous hand-written literals
    /// (0.05 / 1.0 / 0.05 / 1.0 / 1.0) were the PRE-calibration genome and had silently
    /// become a fifth source of default-genome truth, contradicting the one Task 1
    /// established.
    fn default() -> Self {
        let g = worldos_core::types::KernelGenome::default();
        Self {
            diffusion_rate: g.diffusion_rate,
            entropy_coefficient: g.entropy_coefficient,
            mutation_rate: g.mutation_rate,
            attractor_gravity: g.attractor_gravity,
            complexity_bonus: g.complexity_bonus,
            entropy_sink_rate: g.entropy_sink_rate,
            entropy_order_coupling: g.entropy_order_coupling,
            param_spread: g.param_spread,
            myth_decay_per_tick: g.myth_decay_per_tick,
            scar_decay_per_tick: g.scar_decay_per_tick,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdvanceHttpWorldConfig {
    pub world_id: u64,
    pub origin: String,
    pub axiom: Option<serde_json::Value>,
    pub world_seed: Option<serde_json::Value>,
    #[serde(default)]
    pub genome: Option<AdvanceHttpKernelGenome>,
}

#[derive(Debug, Serialize)]
pub struct AdvanceHttpSnapshot {
    pub universe_id: u64,
    pub tick: u64,
    pub state_vector: String,
    pub entropy: f64,
    pub stability_index: f64,
    pub metrics: String,
    pub sci: f64,
    pub instability_gradient: f64,
    pub global_fields: String,
}

#[derive(Debug, Serialize)]
pub struct AdvanceHttpResponse {
    pub ok: bool,
    pub error_message: String,
    pub snapshot: Option<AdvanceHttpSnapshot>,
}

/// M4 fix: single conversion from the HTTP JSON `world_config` shape to the gRPC
/// `WorldConfig` DTO, shared by `/advance`, `/batch-advance` (per item) and `/observe` —
/// so the three HTTP endpoints derive a universe's seed identically instead of each
/// hand-rolling (or, for `/observe`, simply omitting) this conversion.
fn http_world_config_to_grpc(wc: Option<AdvanceHttpWorldConfig>) -> Option<WorldConfig> {
    wc.map(|wc| {
        let g = wc.genome.unwrap_or_default();
        WorldConfig {
            world_id: wc.world_id,
            origin: wc.origin,
            axiom_json: wc.axiom.map(|v| v.to_string()).unwrap_or_else(|| "{}".to_string()),
            world_seed_json: wc.world_seed.map(|v| v.to_string()).unwrap_or_else(|| "{}".to_string()),
            // P2: all TEN dimensions are listed explicitly and none falls back to
            // `..Default::default()`. That fallback is the PROST default (every f64 = 0.0),
            // not the kernel's — and once the five new dimensions became load-bearing it
            // stopped being behaviour-preserving. Anything missing from the request has
            // already been filled by `AdvanceHttpKernelGenome`'s container-level serde
            // default (the calibrated genome) before we get here, so this mapping is
            // total by construction. `transport_http::tests` pins all three cases.
            genome: Some(KernelGenome {
                diffusion_rate: g.diffusion_rate,
                entropy_coefficient: g.entropy_coefficient,
                mutation_rate: g.mutation_rate,
                attractor_gravity: g.attractor_gravity,
                complexity_bonus: g.complexity_bonus,
                entropy_sink_rate: g.entropy_sink_rate,
                entropy_order_coupling: g.entropy_order_coupling,
                param_spread: g.param_spread,
                myth_decay_per_tick: g.myth_decay_per_tick,
                scar_decay_per_tick: g.scar_decay_per_tick,
            }),
        }
    })
}

async fn advance_http(Json(body): Json<AdvanceHttpRequest>) -> Json<AdvanceHttpResponse> {
    let state_bytes = body
        .state_input
        .as_ref()
        .map(|v| serde_json::to_vec(v).unwrap_or_default())
        .unwrap_or_default();

    let world_meta = http_world_config_to_grpc(body.world_config);

    match engine::run_advance(body.universe_id, body.ticks, &state_bytes, world_meta).await {
        Ok(result) => {
            Json(AdvanceHttpResponse {
                ok: true,
                error_message: String::new(),
                snapshot: Some(AdvanceHttpSnapshot {
                    universe_id: body.universe_id,
                    tick: result.tick,
                    state_vector: result.state_vector_json,
                    entropy: result.entropy,
                    stability_index: result.stability_index,
                    metrics: result.metrics_json,
                    sci: result.sci,
                    instability_gradient: result.instability_gradient,
                    global_fields: result.global_fields_json,
                }),
            })
        }
        Err(e) => Json(AdvanceHttpResponse {
            ok: false,
            error_message: e,
            snapshot: None,
        }),
    }
}

// ═══════════════════════════════════════════════════════
// Observe
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct ObserveHttpRequest {
    pub universe_id: u64,
    pub zone_index: u32,
    pub intensity: f64,
    pub state_input: String,
    // P0 fix M4: was missing entirely, so /observe always fell back to the default seed
    // (world_id 0 + universe_id) regardless of the universe's real assigned seed.
    #[serde(default)]
    pub world_config: Option<AdvanceHttpWorldConfig>,
}

async fn observe_http(Json(body): Json<ObserveHttpRequest>) -> Json<AdvanceHttpResponse> {
    let world_meta = http_world_config_to_grpc(body.world_config);
    match engine::run_observe(
        body.universe_id,
        body.zone_index,
        body.intensity,
        body.state_input.as_bytes(),
        world_meta,
    ).await {
        Ok(result) => {
            Json(AdvanceHttpResponse {
                ok: true,
                error_message: String::new(),
                snapshot: Some(AdvanceHttpSnapshot {
                    universe_id: body.universe_id,
                    tick: result.tick,
                    state_vector: result.state_vector_json,
                    entropy: result.entropy,
                    stability_index: result.stability_index,
                    metrics: result.metrics_json,
                    sci: result.sci,
                    instability_gradient: result.instability_gradient,
                    global_fields: result.global_fields_json,
                }),
            })
        }
        Err(e) => Json(AdvanceHttpResponse {
            ok: false,
            error_message: e,
            snapshot: None,
        }),
    }
}

// ═══════════════════════════════════════════════════════
// Merge
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct MergeHttpRequest {
    pub state_a: String,
    pub state_b: String,
}

async fn merge_http(Json(body): Json<MergeHttpRequest>) -> Json<AdvanceHttpResponse> {
    match engine::run_merge(body.state_a.as_bytes(), body.state_b.as_bytes()) {
        Ok(result) => {
            Json(AdvanceHttpResponse {
                ok: true,
                error_message: String::new(),
                snapshot: Some(AdvanceHttpSnapshot {
                    universe_id: 0,
                    tick: result.tick,
                    state_vector: result.state_vector_json,
                    entropy: result.entropy,
                    stability_index: result.stability_index,
                    metrics: result.metrics_json,
                    sci: result.sci,
                    instability_gradient: result.instability_gradient,
                    global_fields: result.global_fields_json,
                }),
            })
        }
        Err(e) => Json(AdvanceHttpResponse {
            ok: false,
            error_message: e,
            snapshot: None,
        }),
    }
}

// ═══════════════════════════════════════════════════════
// BatchAdvance
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct BatchAdvanceHttpRequest {
    pub requests: Vec<AdvanceHttpRequest>,
}

#[derive(Debug, Serialize)]
pub struct BatchAdvanceHttpResponse {
    pub responses: Vec<AdvanceHttpResponse>,
}

async fn batch_advance_http(Json(body): Json<BatchAdvanceHttpRequest>) -> Json<BatchAdvanceHttpResponse> {
    let mut responses = Vec::with_capacity(body.requests.len());
    for req in body.requests {
        let state_bytes = req
            .state_input
            .as_ref()
            .map(|v| serde_json::to_vec(v).unwrap_or_default())
            .unwrap_or_default();

        let world_meta = http_world_config_to_grpc(req.world_config);

        match engine::run_advance(req.universe_id, req.ticks, &state_bytes, world_meta).await {
            Ok(result) => {
                responses.push(AdvanceHttpResponse {
                    ok: true,
                    error_message: String::new(),
                    snapshot: Some(AdvanceHttpSnapshot {
                        universe_id: req.universe_id,
                        tick: result.tick,
                        state_vector: result.state_vector_json,
                        entropy: result.entropy,
                        stability_index: result.stability_index,
                        metrics: result.metrics_json,
                        sci: result.sci,
                        instability_gradient: result.instability_gradient,
                        global_fields: result.global_fields_json,
                    }),
                });
            }
            Err(e) => {
                responses.push(AdvanceHttpResponse {
                    ok: false,
                    error_message: e,
                    snapshot: None,
                });
            }
        }
    }

    Json(BatchAdvanceHttpResponse { responses })
}

// ═══════════════════════════════════════════════════════
// AnalyzeTrajectory
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct TrajectoryPointHttp {
    pub tick: u64,
    pub state: Vec<f64>,
}

#[derive(Debug, Deserialize)]
pub struct TrajectoryAnalysisHttpRequest {
    pub points: Vec<TrajectoryPointHttp>,
    #[serde(default = "default_threshold")]
    pub recurrence_threshold: f64,
}

fn default_threshold() -> f64 {
    0.1
}

#[derive(Debug, Serialize)]
pub struct RegimeTransitionHttp {
    pub from_tick: u64,
    pub to_tick: u64,
    pub distance: f64,
}

#[derive(Debug, Serialize)]
pub struct TrajectoryAnalysisHttpResponse {
    pub is_bounded: bool,
    pub is_recurrent: bool,
    pub recurrence_rate: f64,
    pub max_lyapunov_estimate: f64,
    pub trajectory_variance: f64,
    pub basin_center: Vec<f64>,
    pub basin_radius: f64,
    pub regime_transitions: Vec<RegimeTransitionHttp>,
}

async fn analyze_trajectory_http(Json(body): Json<TrajectoryAnalysisHttpRequest>) -> Json<TrajectoryAnalysisHttpResponse> {
    let proto_points: Vec<TrajectoryPoint> = body
        .points
        .into_iter()
        .map(|p| TrajectoryPoint {
            tick: p.tick,
            state: p.state,
        })
        .collect();

    let result = engine::run_trajectory_analysis(&proto_points, body.recurrence_threshold);

    Json(TrajectoryAnalysisHttpResponse {
        is_bounded: result.is_bounded,
        is_recurrent: result.is_recurrent,
        recurrence_rate: result.recurrence_rate,
        max_lyapunov_estimate: result.max_lyapunov_estimate,
        trajectory_variance: result.trajectory_variance,
        basin_center: result.basin_center,
        basin_radius: result.basin_radius,
        regime_transitions: result
            .regime_transitions
            .into_iter()
            .map(|t| RegimeTransitionHttp {
                from_tick: t.from_tick,
                to_tick: t.to_tick,
                distance: t.distance,
            })
            .collect(),
    })
}

// ═══════════════════════════════════════════════════════
// Evaluate Rules
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct EvaluateRulesHttpRequest {
    pub state: serde_json::Value,
    #[serde(default)]
    pub rules_dsl: Option<String>,
    #[serde(default)]
    pub world_seed: u64,
}

#[derive(Debug, Serialize)]
pub struct EvaluateRulesHttpResponse {
    pub ok: bool,
    pub error_message: String,
    pub outputs: serde_json::Value,
}

async fn evaluate_rules_http(Json(body): Json<EvaluateRulesHttpRequest>) -> Json<EvaluateRulesHttpResponse> {
    let state_json = body.state.to_string();
    let dsl = body.rules_dsl.unwrap_or_default();
    let (ok, error, outputs_json) = engine::run_evaluate_rules(&state_json, &dsl, body.world_seed);
    Json(EvaluateRulesHttpResponse {
        ok,
        error_message: error,
        outputs: serde_json::from_str(&outputs_json).unwrap_or(serde_json::Value::Null),
    })
}

// ═══════════════════════════════════════════════════════
// Process Actors SoA
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct ProcessActorsSoaHttpRequest {
    pub tick: u64,
    #[serde(default)]
    pub world_seed: u64,
    pub ids: Vec<u64>,
    pub zone_ids: Vec<u32>,
    pub hunger: Vec<f32>,
    pub energy: Vec<f32>,
    pub fear: Vec<f32>,
    pub trauma: Vec<f32>,
    pub heroic_types: Vec<u32>,
    pub lineage_ids: Vec<u64>,
    pub memes: Vec<u64>,
    pub traits_matrix: Vec<f32>,
    pub behavior_states: Vec<i32>,
    // we omit complex types for now or use JSON if needed
    #[serde(default)]
    pub actor_archetypes: Vec<String>,
    #[serde(default)]
    pub faction_ids: Vec<i32>,
    #[serde(default)]
    pub faction_loyalty: Vec<f32>,
    #[serde(default)]
    pub is_observed: bool,
    #[serde(default)]
    pub belief_alignments: Vec<f32>,
    #[serde(default)]
    pub actor_tech_levels: Vec<f32>,
}

#[derive(Debug, Serialize)]
pub struct ActorSoaOutputHttp {
    pub action_id: u32,
    pub new_hunger: f32,
    pub new_energy: f32,
    pub new_trauma: f32,
}

#[derive(Debug, Serialize)]
pub struct ProcessActorsSoaHttpResponse {
    pub ok: bool,
    pub error_message: String,
    pub outputs: Vec<ActorSoaOutputHttp>,
}

async fn process_actors_soa_http(Json(body): Json<ProcessActorsSoaHttpRequest>) -> Json<ProcessActorsSoaHttpResponse> {
    let res = engine::run_process_actors_soa(
        body.tick, body.world_seed, body.ids, body.zone_ids, body.hunger, body.energy,
        body.fear, body.trauma, body.heroic_types, body.lineage_ids, body.memes,
        body.traits_matrix, body.behavior_states, vec![], body.actor_archetypes,
        vec![], vec![], vec![], body.faction_ids, body.faction_loyalty,
        body.is_observed, vec![], vec![], body.belief_alignments,
        vec![], body.actor_tech_levels
    );
    Json(ProcessActorsSoaHttpResponse {
        ok: res.ok,
        error_message: res.error_message,
        outputs: res.outputs.into_iter().map(|o| ActorSoaOutputHttp {
            action_id: o.action_id,
            new_hunger: o.new_hunger,
            new_energy: o.new_energy,
            new_trauma: o.new_trauma,
        }).collect(),
    })
}

// ═══════════════════════════════════════════════════════
// Process Fields
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct ProcessFieldsHttpRequest {
    pub fields: Vec<f64>,
    pub neighbor_counts: Vec<u32>,
    pub neighbor_offsets: Vec<u32>,
    pub neighbors: Vec<u32>,
    pub diffusion_rate: f64,
    pub preservation_rate: f64,
}

async fn process_fields_http(Json(body): Json<ProcessFieldsHttpRequest>) -> Json<Vec<f64>> {
    Json(engine::run_process_fields_v7(
        body.fields, body.neighbor_counts, body.neighbor_offsets,
        body.neighbors, body.diffusion_rate, body.preservation_rate
    ))
}

// ═══════════════════════════════════════════════════════
// Compute Metabolism
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct ComputeMetabolismHttpRequest {
    pub populations: Vec<f64>,
    pub biomasses: Vec<f64>,
    pub industries: Vec<f64>,
    pub efficiency: f64,
    pub base_energy: f64,
}

#[derive(Debug, Serialize)]
pub struct ComputeMetabolismHttpResponse {
    pub total_waste: f64,
    pub net_energies: Vec<f64>,
    pub populations: Vec<f64>,
    pub biomasses: Vec<f64>,
}

async fn compute_metabolism_http(Json(body): Json<ComputeMetabolismHttpRequest>) -> Json<ComputeMetabolismHttpResponse> {
    let res = engine::run_compute_metabolism_grid(
        body.populations, body.biomasses, body.industries,
        body.efficiency, body.base_energy
    );
    Json(ComputeMetabolismHttpResponse {
        total_waste: res.total_waste,
        net_energies: res.net_energies,
        populations: res.populations,
        biomasses: res.biomasses,
    })
}

// ═══════════════════════════════════════════════════════
// Vocation & Gravity
// ═══════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct CalculationRequest {
    pub actor_motivation: serde_json::Value,
    pub target_profile: serde_json::Value,
}

async fn calculate_vocation_alignment_http(Json(body): Json<CalculationRequest>) -> Json<serde_json::Value> {
    let alignment = engine::run_calculate_vocation_alignment(
        &body.actor_motivation.to_string(),
        &body.target_profile.to_string()
    );
    Json(serde_json::json!({ "alignment": alignment }))
}

#[derive(Debug, Deserialize)]
pub struct GravityRequest {
    pub rulesets: serde_json::Value,
}

async fn get_combined_gravity_http(Json(body): Json<GravityRequest>) -> Json<serde_json::Value> {
    let gravity = engine::run_get_combined_gravity(&body.rulesets.to_string());
    Json(serde_json::json!({ "gravity": gravity }))
}

// ═══════════════════════════════════════════════════════
// Router
// ═══════════════════════════════════════════════════════

pub fn router() -> Router {
    Router::new()
        .route("/metrics", axum::routing::get(|| async {
            let otel = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok().is_some_and(|value| !value.is_empty());
            format!(
                "# HELP worldos_engine_up Engine HTTP process is serving.\n# TYPE worldos_engine_up gauge\nworldos_engine_up 1\n# HELP worldos_otel_configured 1 when OTEL_EXPORTER_OTLP_ENDPOINT is set.\n# TYPE worldos_otel_configured gauge\nworldos_otel_configured {}\n",
                if otel { 1 } else { 0 }
            )
        }))
        .route("/advance", post(advance_http))
        .route("/merge", post(merge_http))
        .route("/observe", post(observe_http))
        .route("/batch-advance", post(batch_advance_http))
        .route("/analyze-trajectory", post(analyze_trajectory_http))
        .route("/evaluate-rules", post(evaluate_rules_http))
        .route("/process-actors-soa", post(process_actors_soa_http))
        .route("/process-fields", post(process_fields_http))
        .route("/compute-metabolism", post(compute_metabolism_http))
        .route("/calculate-vocation-alignment", post(calculate_vocation_alignment_http))
        .route("/get-combined-gravity", post(get_combined_gravity_http))
}

// ═══════════════════════════════════════════════════════
// Tests — genome mapping across the HTTP transport
// ═══════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    /// Parse the JSON body exactly as axum would, then run the real conversion.
    /// Nothing here is hand-constructed: a hand-built `AdvanceHttpKernelGenome` would
    /// bypass serde and therefore bypass half of what is being tested.
    fn genome_from_request_json(body: &str) -> KernelGenome {
        let req: AdvanceHttpRequest =
            serde_json::from_str(body).expect("body must deserialise the way axum deserialises it");
        http_world_config_to_grpc(req.world_config)
            .expect("world_config was present, so a WorldConfig must come back")
            .genome
            .expect("genome must be populated")
    }

    fn wrap(genome_json: &str) -> String {
        format!(
            r#"{{"universe_id":7,"ticks":1,"world_config":{{
                "world_id":1,"origin":"test","axiom":null,"world_seed":null,
                "genome":{}}}}}"#,
            genome_json
        )
    }

    /// A caller that sends all ten dimensions must get all ten through — none replaced
    /// by a default underneath it.
    ///
    /// Values are deliberately unlike both the kernel default and 0.0, so neither the
    /// prost default nor a silent `KernelGenome::default()` substitution can pass.
    #[test]
    fn test_http_transport_carries_all_ten_genome_dimensions() {
        let g = genome_from_request_json(&wrap(
            r#"{"diffusion_rate":0.011,"entropy_coefficient":1.22,"mutation_rate":0.033,
                "attractor_gravity":1.44,"complexity_bonus":1.55,
                "entropy_sink_rate":0.0166,"entropy_order_coupling":3.77,
                "param_spread":0.488,"myth_decay_per_tick":0.9939,
                "scar_decay_per_tick":0.99411}"#,
        ));

        assert_eq!(g.diffusion_rate, 0.011);
        assert_eq!(g.entropy_coefficient, 1.22);
        assert_eq!(g.mutation_rate, 0.033);
        assert_eq!(g.attractor_gravity, 1.44);
        assert_eq!(g.complexity_bonus, 1.55);
        assert_eq!(
            g.entropy_sink_rate, 0.0166,
            "entropy_sink_rate dropped on the HTTP path → lambda = 0 → entropy pins at 1.0"
        );
        assert_eq!(
            g.entropy_order_coupling, 3.77,
            "entropy_order_coupling dropped → organised zones no longer sink faster"
        );
        assert_eq!(
            g.param_spread, 0.488,
            "param_spread dropped → every zone gets identical multipliers"
        );
        assert_eq!(
            g.myth_decay_per_tick, 0.9939,
            "myth_decay_per_tick dropped → myth_belief multiplied by 0 every tick"
        );
        assert_eq!(
            g.scar_decay_per_tick, 0.99411,
            "scar_decay_per_tick dropped → the whole scar ledger is wiped on tick 1"
        );
    }

    /// A legacy universe whose `kernel_genome` column predates P2 sends only five keys.
    /// Per the project owner's ruling, those universes receive the CALIBRATED genome for
    /// the missing dimensions — not zeros, and not the pre-P2 constants.
    ///
    /// Zeros here are the production defect, so the assertions name them explicitly.
    #[test]
    fn test_legacy_five_key_genome_falls_back_to_the_calibrated_defaults() {
        let d = worldos_core::types::KernelGenome::default();
        let g = genome_from_request_json(&wrap(
            r#"{"diffusion_rate":0.05,"entropy_coefficient":1.0,"mutation_rate":0.05,
                "attractor_gravity":1.0,"complexity_bonus":1.0}"#,
        ));

        // The five keys that WERE sent survive untouched.
        assert_eq!(g.diffusion_rate, 0.05);
        assert_eq!(g.entropy_coefficient, 1.0);

        assert_eq!(g.entropy_sink_rate, d.entropy_sink_rate);
        assert_eq!(g.entropy_order_coupling, d.entropy_order_coupling);
        assert_eq!(g.param_spread, d.param_spread);
        assert_eq!(g.myth_decay_per_tick, d.myth_decay_per_tick);
        assert_eq!(g.scar_decay_per_tick, d.scar_decay_per_tick);

        assert_ne!(g.entropy_sink_rate, 0.0, "lambda = 0 re-pins entropy at the ceiling");
        assert_ne!(g.scar_decay_per_tick, 0.0, "a zero decay wipes the scar ledger every tick");
        assert_ne!(g.myth_decay_per_tick, 0.0, "a zero decay zeroes myth_belief every tick");
    }

    /// `world_config` present but `genome` absent entirely. `unwrap_or_default()` must
    /// yield the kernel's calibrated genome, not a locally re-typed literal set.
    #[test]
    fn test_absent_genome_falls_back_to_the_kernel_default_not_a_local_literal() {
        let d = worldos_core::types::KernelGenome::default();
        let req: AdvanceHttpRequest = serde_json::from_str(
            r#"{"universe_id":7,"ticks":1,"world_config":{
                "world_id":1,"origin":"test","axiom":null,"world_seed":null}}"#,
        )
        .expect("body must deserialise");
        let g = http_world_config_to_grpc(req.world_config)
            .expect("world_config present")
            .genome
            .expect("genome must be populated even when absent from the request");

        assert_eq!(g.diffusion_rate, d.diffusion_rate);
        assert_eq!(g.entropy_coefficient, d.entropy_coefficient);
        assert_eq!(g.mutation_rate, d.mutation_rate);
        assert_eq!(g.attractor_gravity, d.attractor_gravity);
        assert_eq!(g.complexity_bonus, d.complexity_bonus);
        assert_eq!(g.entropy_sink_rate, d.entropy_sink_rate);
        assert_eq!(g.entropy_order_coupling, d.entropy_order_coupling);
        assert_eq!(g.param_spread, d.param_spread);
        assert_eq!(g.myth_decay_per_tick, d.myth_decay_per_tick);
        assert_eq!(g.scar_decay_per_tick, d.scar_decay_per_tick);
    }

    /// `/observe` and `/batch-advance` share `http_world_config_to_grpc` with `/advance`,
    /// and their request DTOs must keep parsing the same ten-key genome shape. If someone
    /// gives one endpoint a private genome DTO again, this stops compiling or reds.
    #[test]
    fn test_observe_parses_the_same_ten_key_genome_shape() {
        let body = r#"{"universe_id":7,"zone_index":0,"intensity":0.5,"state_input":"{}",
            "world_config":{"world_id":1,"origin":"test","axiom":null,"world_seed":null,
            "genome":{"diffusion_rate":0.011,"entropy_coefficient":1.22,"mutation_rate":0.033,
                "attractor_gravity":1.44,"complexity_bonus":1.55,"entropy_sink_rate":0.0166,
                "entropy_order_coupling":3.77,"param_spread":0.488,
                "myth_decay_per_tick":0.9939,"scar_decay_per_tick":0.99411}}}"#;
        let req: ObserveHttpRequest = serde_json::from_str(body).expect("observe body must parse");
        let g = http_world_config_to_grpc(req.world_config)
            .expect("world_config present")
            .genome
            .expect("genome must be populated");
        assert_eq!(g.entropy_sink_rate, 0.0166);
        assert_eq!(g.scar_decay_per_tick, 0.99411);
    }
}
