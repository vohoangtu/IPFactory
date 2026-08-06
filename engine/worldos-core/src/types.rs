use std::collections::HashMap;
use crate::agent::Agent;
use serde::{Deserialize, Serialize};
use crate::sharding::{ShardId, ShardMap, GhostZone};
 
pub type Fix = f64;

/// World: genotype, immutable rules. Not ticked.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorldConfig {
    pub world_id: u64,
    #[serde(default)]
    pub axiom: Option<serde_json::Value>,
    #[serde(default)]
    pub world_seed: Option<serde_json::Value>,
    pub origin: String,
    #[serde(default)]
    pub genome: Option<KernelGenome>,
    #[serde(default)]
    pub behavior_graph: Option<Vec<crate::behavior_graph::BehaviorNode>>,
    #[serde(default)]
    pub sharding_config: Option<ShardMap>,
}

impl WorldConfig {
    /// Seed tất định cho mọi lời gọi `crate::rng::*`.
    ///
    /// Ưu tiên `world_seed` do Laravel truyền xuống. Hỗ trợ số, chuỗi (băm bằng FNV-1a
    /// 64-bit), và OBJECT — vì `World::$world_seed` ở Laravel được cast `array` và trên
    /// thực tế luôn được ghi dưới dạng object JSON (`{"seed": 12345}` ở
    /// `RunDemoScenario`, `{"entropy_hash": ...}` ở `SimulationPRNG`, có thể kèm thêm các
    /// khoá khác như `inspiration_pool` không liên quan đến seed). Khi không có gì dùng
    /// được, quay về `world_id + universe_id` — giữ nguyên hành vi cũ để không làm vỡ các
    /// vũ trụ đang chạy mà chưa gán seed.
    pub fn seed_u64(&self, universe_id: u64) -> u64 {
        match &self.world_seed {
            Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0),
            Some(serde_json::Value::String(s)) => Self::hash_seed_string(s),
            Some(serde_json::Value::Object(map)) => {
                // Ưu tiên "seed" — khoá tường minh, dành riêng cho world seed. "entropy_hash"
                // là khoá của `SimulationPRNG` (PHP), được sinh ra cho một PRNG khác nhưng
                // cùng vai trò "nguồn entropy của world" nên chấp nhận làm phương án dự
                // phòng khi "seed" vắng mặt. Các khoá khác (vd "inspiration_pool") không
                // liên quan đến seed và bị bỏ qua.
                match map.get("seed").or_else(|| map.get("entropy_hash")) {
                    Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0),
                    Some(serde_json::Value::String(s)) => Self::hash_seed_string(s),
                    _ => self.world_id.wrapping_add(universe_id),
                }
            }
            _ => self.world_id.wrapping_add(universe_id),
        }
    }

    fn hash_seed_string(s: &str) -> u64 {
        s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniverseState {
    pub universe_id: u64,
    pub tick: u64,
    pub zones: Vec<ZoneStateSerial>,
    pub global_entropy: Fix,
    pub knowledge_core: Fix,
    #[serde(default)]
    pub instability_gradient: Fix,
    #[serde(default)]
    pub sci: Fix, // Structural Coherence Index (§4.3)
    #[serde(default)]
    pub global_fields: CivilizationFields,
    #[serde(default)]
    pub scars: Vec<StructuredScar>,
    #[serde(default)]
    pub attractors: Vec<CivilizationAttractor>,
    #[serde(default)]
    pub dark_attractors: Vec<DarkAttractor>,
    /// Deep Sim Phase 4: macro agents (army, ruler, trader). Laravel spawns; kernel applies pressure.
    #[serde(default)]
    pub macro_agents: Vec<MacroAgent>,
    #[serde(default)]
    pub actor_table: ActorTable,
    #[serde(default)]
    pub behavior_context: BehaviorContext,
    #[serde(default)]
    pub local_shard_id: ShardId,
    #[serde(default)]
    pub ghost_zones: Vec<GhostZone>,
    #[serde(default)]
    pub archetype_discovery: Option<DiscoveryResult>,
    #[serde(default)]
    pub narrative_tags: Vec<NarrativeTag>,
    #[serde(default)]
    pub fork_recommendation: bool,
    #[serde(default)]
    pub axioms: HashMap<String, Fix>,
    #[serde(default)]
    pub pending_history_events: Vec<HistoricalEventRaw>,
    #[serde(default)]
    pub pending_celebrities: Vec<CelebrityRaw>,
    #[serde(default)]
    pub pending_artifacts: Vec<ArtifactRaw>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalEventRaw {
    pub tick: u64,
    pub zone_id: u32,
    pub event_type: String,
    pub impact_score: f64,
    pub trigger_data: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CelebrityRaw {
    pub id: u64,
    pub zone_id: u32,
    pub fame: f64,
    pub vocation: String,
    pub origin_tick: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRaw {
    pub id: u64,
    pub zone_id: u32,
    pub mass: f64,
    pub knowledge_encoded: f64,
    pub origin_tick: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneStateSerial {
    pub id: u32,
    pub state: ZoneState,
    pub neighbors: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ZoneId(pub u32);

/// Vector tham số vận hành của một vũ trụ — mười chiều kể từ P2.
///
/// **Khoá thiếu = giá trị ĐÃ HIỆU CHUẨN, không phải hằng tiền-P2.** `#[serde(default)]` đặt
/// ở mức CONTAINER, nên mọi khoá vắng mặt trong JSON rơi về `KernelGenome::default()` bên
/// dưới — tức bộ genome mà `bin/calibrate` chọn ra.
///
/// Đây là QUYẾT ĐỊNH CỦA CHỦ DỰ ÁN ở vòng review cuối P2, và nó đảo lại chủ ý ghi ở Task 2
/// ("state_vector cũ được ghi dưới luật 'không có sink', nên đọc lại nó phải cho đúng hành
/// vi cũ"). Lý do đảo:
///
///   1. `GrpcRequestBuilder.php` **đã** làm đúng như vậy từ Task 1 —
///      `$genome['x'] ?? KernelMutationService::DEFAULT_GENOME['x']`, với DEFAULT_GENOME là
///      genome đã hiệu chuẩn. `transport_http.rs` giờ cũng vậy. Ba câu trả lời khác nhau cho
///      cùng câu hỏi "khoá thiếu nghĩa là gì" chính là khiếm khuyết Task 1 tồn tại để đóng.
///   2. `SnapshotManager::SCHEMA_VERSION = 3` và cảnh báo ranh giới ở frontend CHỈ có nghĩa
///      dưới cách đọc này: chúng tồn tại vì ngữ nghĩa ĐỔI với vũ trụ đang chạy. Nếu vũ trụ cũ
///      giữ nguyên động lực học cũ thì không có ranh giới nào để cảnh báo.
///   3. Mặc định 0.0 cho `entropy_sink_rate` không "trung tính": λ = 0 ghim entropy ở trần
///      1.0 — đúng khiếm khuyết nhánh này tồn tại để sửa.
///
/// Hệ quả: `zone_params::DEFAULT_PARAM_SPREAD`, `scar_ledger::{SCAR,MYTH}_DECAY_PER_TICK`
/// mất người dùng cuối cùng và đã bị xoá. Giá trị tiền-P2 của chúng (0.5 / 0.995 / 0.995)
/// được ghi lại ở mô tả ranh giới schema 2→3 phía frontend và ở
/// docs/superpowers/specs/2026-08-06-genome-calibration-results.md.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KernelGenome {
    pub diffusion_rate: Fix,
    pub entropy_coefficient: Fix,
    pub mutation_rate: Fix,
    pub attractor_gravity: Fix,
    pub complexity_bonus: Fix,

    // --- P2: năm chiều mới ---
    /// λ_base — tốc độ sink entropy vô điều kiện. 0.0 = tắt sink (hành vi tiền-P2, và
    /// KHÔNG còn là mặc định của bất kỳ đường nào).
    pub entropy_sink_rate: Fix,
    /// κ — mức tổ chức của zone khuếch đại sink bao nhiêu. 0.0 = không phụ thuộc tổ chức.
    pub entropy_order_coupling: Fix,
    /// Biên độ biến thiên tham số theo vùng. Trước P2 là hằng `PARAM_SPREAD = 0.5` trong
    /// zone_params.rs.
    pub param_spread: Fix,
    /// Trước P2 là hằng `MYTH_DECAY_PER_TICK = 0.995` trong scar_ledger.rs.
    pub myth_decay_per_tick: Fix,
    /// Trước P2 là hằng `SCAR_DECAY_PER_TICK = 0.995` trong scar_ledger.rs.
    pub scar_decay_per_tick: Fix,
}

impl Default for KernelGenome {
    /// Hiệu chuẩn LẠI ở Task 9b (2026-08-06) sau khi sửa hai khiếm khuyết của vòng Task 9:
    /// `objective()` có `target_event_density = 20.0` nằm dưới TOÀN BỘ dải khả dĩ đo được
    /// `[31, 3881]` (nên "phạt hai đầu" thực chất là phạt một đầu), và `bin/calibrate` lấy
    /// mẫu `scar_decay_per_tick` xuống tới 0.98 — dưới bất biến trí nhớ mà
    /// `scar_ledger::tests::test_strong_scars_outlive_weak_ones` đã khẳng định từ trước.
    ///
    /// Fix round 1 sửa tiếp: cửa sổ khả thi của `scar_decay_per_tick` và `myth_decay_per_tick`
    /// được suy ra từ MỌI assertion của các test bất biến sổ scar (round 0 chỉ suy ra một
    /// vế và làm vế kia tệ đi) — xem `scar_ledger::{SCAR_DECAY_MIN, SCAR_DECAY_MAX,
    /// MYTH_DECAY_MAX}`. Genome thắng là CÙNG một trial như round 0, chỉ khác đúng hai
    /// chiều có cận đổi.
    ///
    /// Hạng 1/1000 trial × 3 seed × 2000 tick dưới hàm mục tiêu đã sửa: **J = 3.856349** so
    /// với genome Task 9 chấm bằng CÙNG hàm mục tiêu đó, **J = 0.700462**. Lưu ý: con số J
    /// này KHÔNG so được với J của Task 9 (1.463870) — thang của hàm mục tiêu đã đổi; chỉ
    /// so được trong cùng một vòng.
    ///
    /// Xem docs/superpowers/specs/2026-08-06-genome-calibration-results.md.
    ///
    /// `param_spread`, `myth_decay_per_tick`, `scar_decay_per_tick` KHÔNG còn bằng hằng số
    /// chúng từng thay thế (0.5 / 0.995 / 0.995) — đó là điểm khác Default cũ.
    ///
    /// Kể từ vòng review cuối, ĐÂY LÀ NGUỒN DUY NHẤT của "khoá genome thiếu thì lấy gì":
    /// `#[serde(default)]` mức container ở trên trỏ thẳng vào hàm này, nên vũ trụ cũ và vũ
    /// trụ mới nhận CÙNG một bộ giá trị. Xem doc của struct để biết vì sao chủ ý ban đầu
    /// (giữ hành vi tiền-P2 cho vũ trụ cũ) bị đảo.
    fn default() -> Self {
        Self {
            diffusion_rate: 0.007502435500062972,
            entropy_coefficient: 1.8127075739240304,
            mutation_rate: 0.02934905167352998,
            attractor_gravity: 1.5659595174906036,
            complexity_bonus: 1.2935979652903693,
            entropy_sink_rate: 0.030719800418673737,
            entropy_order_coupling: 2.3390024979827944,
            param_spread: 0.8649165706270756,
            myth_decay_per_tick: 0.9954972432926025,
            scar_decay_per_tick: 0.99283193035378,
        }
    }
}

/// Cultural vector C_z: ~5–8 dimensions in [0,1].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CulturalVector {
    #[serde(default)]
    pub tradition_rigidity: Fix,
    #[serde(default)]
    pub innovation_openness: Fix,
    #[serde(default)]
    pub collective_trust: Fix,
    #[serde(default)]
    pub violence_tolerance: Fix,
    #[serde(default)]
    pub institutional_respect: Fix,
    #[serde(default)]
    pub myth_belief: Fix,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZonePressures {
    #[serde(default)]
    pub war: Fix,
    #[serde(default)]
    pub economic: Fix,
    #[serde(default)]
    pub religious: Fix,
    #[serde(default)]
    pub migration: Fix,
    #[serde(default)]
    pub innovation: Fix,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NarrativeTag {
    pub slug: String,
    pub weight: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredScar {
    pub tick: u64,
    /// Cường độ hiện tại. Tiêu tán mỗi tick; dưới ngưỡng sàn thì scar bị quên hẳn.
    /// Scar mạnh nhất là ứng viên cho khải lộ — xem `scar_ledger.rs`.
    #[serde(default = "default_scar_intensity")]
    pub intensity: Fix,
    pub category: String,
    pub description: String,
    #[serde(default)]
    pub actor_id: Option<u64>,
    #[serde(default)]
    pub zone_id: Option<u32>,
    #[serde(default)]
    pub caused_by_id: Option<u64>,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

/// Scar ghi trước khi có sổ scar coi như cường độ đầy đủ.
fn default_scar_intensity() -> Fix {
    1.0
}

/// Level 7 Attractor Fields: Survival, Power, Wealth, Knowledge, Meaning.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CivilizationFields {
    #[serde(default)]
    pub survival: Fix,
    #[serde(default)]
    pub reproduction: Fix,
    #[serde(default)]
    pub wealth: Fix,
    #[serde(default)]
    pub power: Fix,
    #[serde(default)]
    pub knowledge: Fix,
    #[serde(default)]
    pub meaning: Fix,
    #[serde(default)]
    pub status: Fix,
    #[serde(default)]
    pub belonging: Fix,
    // Macro Phase 4 Purification
    #[serde(default)]
    pub authority: Fix,
    #[serde(default)]
    pub fear_macro: Fix,
    #[serde(default)]
    pub order_macro: Fix,
    #[serde(default)]
    pub entropy_macro: Fix,
    #[serde(default)]
    pub resonance: Fix,
}

/// Cascade phase per zone: pressure above threshold advances Normal → Famine → Riots → Collapse.
///
/// `PartialOrd`/`Ord` derive theo thứ tự khai báo (Normal < Famine < Riots < Collapse) —
/// đúng thứ tự leo thang, và là thứ `BTreeMap` trong `quality::cascade_phase_shannon_entropy`
/// dùng để cố định thứ tự duyệt (xem ghi chú determinism ở đó).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CascadePhase {
    #[default]
    Normal,
    Famine,
    Riots,
    Collapse,
}

/// Deep Sim Phase 4: Macro agent type (rulers, armies, traders). Few per civ/zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MacroAgentType {
    Army,
    Ruler,
    Trader,
}

/// Macro agent: zone_id, type, strength. Laravel spawns; Rust applies pressure/effect.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroAgent {
    pub zone_id: u32,
    #[serde(rename = "type")]
    pub agent_type: MacroAgentType,
    #[serde(default)]
    pub strength: f64,
    #[serde(default)]
    pub leader_id: Option<u64>,
}

/// Civilization phase: Tribal → Agrarian → Kingdom → Empire → Industrial → Information (§Level-8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CivilizationPhase {
    #[default]
    Tribal,
    Agrarian,
    Kingdom,
    Empire,
    Industrial,
    Information,
}

/// Simulation intelligence archetypes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchetypeProfile {
    pub name: String,
    pub survival: Fix,
    pub reproduction: Fix,
    pub wealth: Fix,
    pub power: Fix,
    pub knowledge: Fix,
    pub meaning: Fix,
    pub status: Fix,
    pub belonging: Fix,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub name: String,
    pub distance: f64,
    pub is_novel: bool,
}

/// Biome types for ecological simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Biome {
    #[default]
    Barren,
    Tundra,
    Forest,
    Steppe,
    Desert,
    Ocean,
}

/// Ecological metrics for a zone.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcologicalFields {
    #[serde(default)]
    pub biodiversity: Fix,
    #[serde(default)]
    pub biomass: Fix,
    #[serde(default)]
    pub resource_stress: Fix,
}

/// Civilization Attractor: zone emits field that pulls neighbor civ_fields (Rome, Athens, Venice...).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CivilizationAttractor {
    pub id: u64,
    pub zone_id: u32,
    pub power: f64,
    pub wealth: f64,
    pub knowledge: f64,
    pub meaning: f64,
    pub survival: f64,
    pub radius: f64,
    pub decay: f64,
}

/// Dark Attractor: high entropy/trauma/inequality pulls zone toward collapse.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DarkAttractor {
    pub id: u64,
    pub entropy_threshold: f64,
    pub trauma_threshold: f64,
    pub inequality_threshold: f64,
    pub pull_strength: f64,
    pub collapse_probability: f64,
}

/// Outcome of a simulated future branch (Possibility Space Navigator).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FutureOutcome {
    pub entropy: f64,
    pub knowledge: f64,
    pub sci: f64,
    pub tick: u64,
}

impl CulturalVector {
    pub fn clamp_mut(&mut self) {
        let zero = 0.0;
        let one = 1.0;
        self.tradition_rigidity = self.tradition_rigidity.clamp(zero, one);
        self.innovation_openness = self.innovation_openness.clamp(zero, one);
        self.collective_trust = self.collective_trust.clamp(zero, one);
        self.violence_tolerance = self.violence_tolerance.clamp(zero, one);
        self.institutional_respect = self.institutional_respect.clamp(zero, one);
        self.myth_belief = self.myth_belief.clamp(zero, one);
    }
}

impl CivilizationFields {
    pub fn clamp_mut(&mut self) {
        let zero = 0.0;
        let one = 1.0;
        self.survival = self.survival.clamp(zero, one);
        self.power = self.power.clamp(zero, one);
        self.wealth = self.wealth.clamp(zero, one);
        self.knowledge = self.knowledge.clamp(zero, one);
        self.meaning = self.meaning.clamp(zero, one);
        self.authority = self.authority.clamp(zero, one);
        self.fear_macro = self.fear_macro.clamp(zero, one);
        self.order_macro = self.order_macro.clamp(zero, one);
        self.entropy_macro = self.entropy_macro.clamp(zero, one);
        self.resonance = self.resonance.clamp(zero, one);
    }
}

impl ZonePressures {
    pub fn clamp_mut(&mut self) {
        let zero = 0.0;
        let one = 1.0;
        self.war = self.war.clamp(zero, one);
        self.economic = self.economic.clamp(zero, one);
        self.religious = self.religious.clamp(zero, one);
        self.migration = self.migration.clamp(zero, one);
        self.innovation = self.innovation.clamp(zero, one);
    }
}

/// Zone state: material + knowledge + cultural (per WORLDOS_V6 §4).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneState {
    #[serde(default)]
    pub base_mass: Fix,
    #[serde(default)]
    pub structured_mass: Fix,
    #[serde(default)]
    pub free_energy: Fix,
    /// Normalized [0,1]: higher = more disorder/fragility.
    #[serde(default)]
    pub entropy: Fix,
    #[serde(default)]
    pub cultural: CulturalVector,
    /// MaterialStress ∝ entropy + depletion + structured fragility (§4.1).
    #[serde(default)]
    pub material_stress: Fix,
    #[serde(default)]
    pub embodied_knowledge: Fix,
    #[serde(default)]
    pub inequality: Fix,
    #[serde(default)]
    pub trauma: Fix,
    #[serde(default)]
    pub tech_ceiling: Fix,
    #[serde(default)]
    pub knowledge_frontier: Fix,
    #[serde(default)]
    pub active_materials: Vec<ActiveMaterial>,
    #[serde(default)]
    pub agents: Vec<Agent>,
    #[serde(default)]
    pub regional_scars: Fix, // Normalized scar pressure (0.0 - 1.0)
    #[serde(default)]
    pub quantum_overlay: Option<QuantumOverlay>,
    #[serde(default)]
    pub cascade_phase: CascadePhase,
    #[serde(default)]
    pub civ_fields: CivilizationFields,
    #[serde(default)]
    pub phase: CivilizationPhase,
    /// Population proxy [0,1] for population flow diffusion (Doc 21 §4.1). Pressure = pop / resources proxy.
    #[serde(default)]
    pub population_proxy: f64,
    /// Resource capacity [0,1] from geography/agriculture (Deep Sim Phase 1). When > 0, used for population pressure; else fallback to f(base_mass, material_stress).
    #[serde(default)]
    pub resource_capacity: f64,
    /// Wealth/resource proxy [0,1] for trade flow between zones (Deep Sim Phase C). Flow: k_trade * (wealth_i - wealth_j); when 0, initialized from resource_capacity or (base_mass, material_stress).
    #[serde(default)]
    pub wealth_proxy: f64,
    #[serde(default)]
    pub eco_fields: EcologicalFields,
    #[serde(default)]
    pub pressures: ZonePressures,
    #[serde(default)]
    pub biome: Biome,
}

/// Quantum Overlay: Controls probabilistic state and observer effect (§57).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumOverlay {
    pub superposition_depth: Fix, // 0.0 (Collapsed) to 1.0 (Deep Superposition)
    pub observer_presence: Fix,    // 0.0 to 1.0
    pub probability_decay: Fix,    // Speed of collapse
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveMaterial {
    pub slug: String,
    pub output: f64, // Normalized output level (0.0 - 1.0)
    pub pressure_coefficients: PressureCoefficients,
    #[serde(default)]
    pub recursive_core: Option<RecursiveCore>,
}

// ==========================================
// CORE-SIMULATION DIVERGENCE LAYER MODELS
// ==========================================

/// Macro Layer: Civilization Emotion Field
/// Fields diffuse across zones influencing crowd and actor behaviors.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EmotionField {
    #[serde(default)]
    pub fear: f32,
    #[serde(default)]
    pub anger: f32,
    #[serde(default)]
    pub hope: f32,
    #[serde(default)]
    pub trust: f32,
}

/// Meso Layer: Crowd Dynamics
/// Generated dynamically by clustering actors with similar locations and emotions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Crowd {
    pub id: u64,
    pub zone_id: u32,
    pub size: u32,
    pub emotion: EmotionField,
    pub dominant_meme: u64, // Extracted bitmask of dominant meme
}

/// Micro Layer: Behavior Graph Node
/// Represents a state in the actor's decision graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorNode {
    pub id: u32,
    pub action_id: u32,
    // (Optional) Expressions or conditions evaluated by the Rule VM
    // pub conditions: Vec<Condition>, 
    // pub transitions: Vec<u32>,
}

/// Actor Storage: Struct of Arrays (SoA) Layout for maximum performance
/// Scales to 1,000,000 actors.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ActorTable {
    pub ids: Vec<u64>,
    pub hunger: Vec<f32>,
    pub energy: Vec<f32>,
    pub fear: Vec<f32>,
    pub traits_mask: Vec<u64>,     // Bitmask for personality traits
    pub memes_mask: Vec<u64>,      // Bitmask for cultural memes
    pub zone_ids: Vec<u32>,        // Zone ID mapping
    pub current_node: Vec<u16>,    // Current node ID in the Behavior Graph
    pub heroic_type: Vec<u8>,      // V7: 0=None, 1=Scientist, etc.
    pub lineage_id: Vec<u64>,     // V7: 0=None
    pub intents: Vec<String>,      // Decision intent slug
    pub mental_states: Vec<String>, // JSON serialized mental state
}

impl ActorTable {
    pub fn new() -> Self {
        Self::default()
    }
    
    pub fn push(&mut self, id: u64, zone: u32) {
        self.ids.push(id);
        self.hunger.push(0.0);
        self.energy.push(1.0);
        self.fear.push(0.0);
        self.traits_mask.push(0);
        self.memes_mask.push(0);
        self.zone_ids.push(zone);
        self.current_node.push(0); // 0 = Idle node
        self.heroic_type.push(0);
        self.lineage_id.push(0);
        self.intents.push(String::new());
        self.mental_states.push(String::new());
    }
}

/// Simulation Global State for Behaviors
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BehaviorContext {
    pub emotion_fields: Vec<EmotionField>, // Indexed by zone_id
    #[serde(default)]
    pub crowd_rules: Vec<CrowdRule>,
    #[serde(default)]
    pub social_rules: Vec<SocialRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrowdRule {
    pub min_anger: f32,
    pub min_fear: f32,
    pub min_size: u32,
    pub influence: CrowdInfluence,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CrowdInfluence {
    SetNode(u16),
    AddFear(f32),
    AddAnger(f32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialRule {
    pub condition: SocialCondition,
    pub action: SocialAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SocialCondition {
    FearGt(f32),
    TrustLt(f32),
    AngerGt(f32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SocialAction {
    SetTraitMask(u64),
    SetNode(u16),
}

// ==========================================

/// Recursive Core: Metadata for a nested simulation running inside a material (§59).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecursiveCore {
    pub layer: u32,             // 1 for first nested level
    pub virtual_entropy: f64,   // Entropy inside the sim
    pub virtual_knowledge: f64, // Knowledge generated inside
    pub feedback_loop: f64,     // How much it affects the parent zone
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PressureCoefficients {
    #[serde(default)]
    pub entropy: f64,
    #[serde(default)]
    pub order: f64,
    #[serde(default)]
    pub innovation: f64,
    #[serde(default)]
    pub growth: f64,
}

impl ZoneState {
    pub fn new(base_mass: Fix) -> Self {
        Self {
            base_mass,
            structured_mass: 0.0,
            free_energy: base_mass * 0.1,
            entropy: 0.0,
            cultural: CulturalVector::default(),
            material_stress: 0.0,
            embodied_knowledge: 0.0,
            inequality: 0.0,
            trauma: 0.0,
            tech_ceiling: 1.0,
            knowledge_frontier: 0.0,
            active_materials: Vec::new(),
            agents: Vec::new(),
            regional_scars: 0.0,
            quantum_overlay: None,
            cascade_phase: CascadePhase::Normal,
            civ_fields: CivilizationFields::default(),
            phase: CivilizationPhase::Tribal,
            population_proxy: 0.0, // Keeping flow-specific proxies float for now to minimize ripple
            resource_capacity: 0.0,
            wealth_proxy: 0.0,
            biome: Biome::Barren,
            eco_fields: EcologicalFields::default(),
            pressures: ZonePressures::default(),
        }
    }

    /// Invariant: structured_mass <= base_mass.
    pub fn enforce_invariant(&mut self) {
        if self.structured_mass > self.base_mass {
            self.structured_mass = self.base_mass;
        }
        self.entropy = self.entropy.clamp(0.0, 1.0);
    }

    /// MaterialStress ~ entropy + (1 - structured/base) + fragility (§4.1).
    pub fn update_material_stress(&mut self) {
        let depletion = if self.base_mass > 0.0 {
            1.0 - (self.structured_mass / self.base_mass)
        } else {
            0.0
        };
        let fragility = self.entropy * (self.structured_mass / (self.base_mass + 0.000001));
        // MaterialStress = f(entropy, depletion, fragility) + scar pressure (§4.1)
        self.material_stress = (self.entropy * 0.3 + depletion * 0.2 + fragility * 0.2 + self.regional_scars * 0.3).clamp(0.0, 1.0);
    }
}

/// Universe snapshot for output (stored by Laravel).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniverseSnapshot {
    pub universe_id: u64,
    pub tick: u64,
    pub state_vector: serde_json::Value,
    pub entropy: Option<f64>,
    pub stability_index: Option<f64>,
    pub metrics: Option<serde_json::Value>,
}

impl UniverseSnapshot {
    pub fn empty(universe_id: u64, tick: u64) -> Self {
        Self {
            universe_id,
            tick,
            state_vector: serde_json::json!({}),
            entropy: None,
            stability_index: None,
            metrics: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationMetrics {
    pub order: f64,
    pub energy: f64,
    pub ip_score: f64,
    pub knowledge_core: f64,
    pub tech_ceiling_avg: f64,
    pub knowledge_frontier_avg: f64,
    pub instability_gradient: f64,
    pub zone_count: u32,
    pub civ_fields: CivilizationFields,
    pub scars: Vec<StructuredScar>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub world_id: u64,
    pub axiom: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_material_stress_logic() {
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 50.0;
        z.entropy = 0.5;
        z.update_material_stress();

        // new formula weights: entropy(0.3), depletion(0.2), fragility(0.2), regional_scars(0.3)
        // 0.5*0.3 (entropy) + 0.5*0.2 (depletion) + 0.25*0.2 (fragility) + 0.0*0.3 (scars)
        // = 0.15 + 0.1 + 0.05 + 0.0 = 0.3
        assert!((z.material_stress - 0.3).abs() < 1e-6);
    }

    #[test]
    fn test_seed_u64_from_number() {
        let w = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!(42)),
            ..Default::default()
        };
        assert_eq!(w.seed_u64(99), 42);
    }

    #[test]
    fn test_seed_u64_from_string_is_stable_and_distinct() {
        let mk = |s: &str| WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!(s)),
            ..Default::default()
        };
        let a = mk("alpha").seed_u64(1);
        let b = mk("beta").seed_u64(1);
        assert_eq!(a, mk("alpha").seed_u64(1), "cùng chuỗi phải cho cùng seed");
        assert_ne!(a, b, "chuỗi khác phải cho seed khác");
        assert_ne!(a, 0, "seed chuỗi không được suy biến về 0");
    }

    #[test]
    fn test_seed_u64_fallback_uses_world_and_universe() {
        let w = WorldConfig { world_id: 5, world_seed: None, ..Default::default() };
        assert_eq!(w.seed_u64(7), 12);
    }

    /// M2: `World::$world_seed` ở Laravel luôn là OBJECT trên thực tế
    /// (`['seed' => 12345]` ở RunDemoScenario). Trước fix, nhánh `_` bắt object này và
    /// rơi về fallback world_id+universe_id — seed thật không bao giờ tới kernel.
    #[test]
    fn test_seed_u64_from_object_with_seed_key() {
        let w = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!({"seed": 12345})),
            ..Default::default()
        };
        assert_eq!(w.seed_u64(99), 12345);
    }

    /// `SimulationPRNG::forUniverse` (PHP) ghi seed dưới khoá "entropy_hash", không phải
    /// "seed". Chấp nhận khoá này làm phương án dự phòng.
    #[test]
    fn test_seed_u64_from_object_with_entropy_hash_key() {
        let w = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!({"entropy_hash": 777})),
            ..Default::default()
        };
        assert_eq!(w.seed_u64(99), 777);
    }

    /// "seed" thắng "entropy_hash" khi cả hai cùng có mặt (precedence tường minh).
    #[test]
    fn test_seed_u64_object_seed_key_takes_precedence_over_entropy_hash() {
        let w = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!({"seed": 111, "entropy_hash": 999})),
            ..Default::default()
        };
        assert_eq!(w.seed_u64(99), 111);
    }

    /// Object chỉ chứa các khoá không liên quan đến seed (vd "inspiration_pool" ở
    /// PreCreateInjectionStep) phải rơi về fallback world_id+universe_id, không phải 0.
    #[test]
    fn test_seed_u64_object_without_seed_or_entropy_hash_falls_back() {
        let w = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!({"inspiration_pool": 3})),
            ..Default::default()
        };
        assert_eq!(w.seed_u64(7), 12);
    }

    /// Object với "seed" dạng chuỗi phải băm giống hệt nhánh String cấp cao nhất — bảo
    /// toàn hành vi băm chuỗi, không phải một đường băm khác.
    #[test]
    fn test_seed_u64_object_seed_string_matches_top_level_string_hash() {
        let top_level = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!("alpha")),
            ..Default::default()
        };
        let nested = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!({"seed": "alpha"})),
            ..Default::default()
        };
        assert_eq!(top_level.seed_u64(1), nested.seed_u64(1));
    }
}

#[cfg(test)]
mod genome_tests {
    use super::*;

    /// Task 9b hiệu chuẩn lại (giá trị dưới đây là của vòng 9b, không phải vòng 9):
    /// `param_spread`, `myth_decay_per_tick`, `scar_decay_per_tick`
    /// của genome mặc định KHÔNG còn bằng hằng chúng từng thay thế — search 10 chiều
    /// (`bin/calibrate`) tìm ra bộ giá trị điểm J cao hơn hẳn (J = 3.856349 so với
    /// 0.700462 của genome Task 9, chấm bằng cùng hàm mục tiêu đã sửa ở Task 9b).
    /// Test này PIN giá trị đã hiệu chuẩn, và cố ý khẳng định nó LỆCH khỏi hằng tiền-P2.
    ///
    /// Xem docs/superpowers/specs/2026-08-06-genome-calibration-results.md.
    #[test]
    fn test_new_dimensions_default_to_the_calibrated_values() {
        let g = KernelGenome::default();
        assert_eq!(g.param_spread, 0.8649165706270756);
        assert_eq!(g.myth_decay_per_tick, 0.9954972432926025);
        assert_eq!(g.scar_decay_per_tick, 0.99283193035378);
        // Hằng tiền-P2, viết thẳng ở đây vì chúng KHÔNG còn tồn tại trong mã: mục đích của
        // dòng này là khẳng định schema 2→3 thật sự đổi ngữ nghĩa, chứ không phải một
        // đợt hiệu chuẩn tình cờ rơi trúng giá trị cũ.
        assert_ne!(g.param_spread, 0.5, "param_spread vẫn là hằng tiền-P2");
        assert_ne!(g.myth_decay_per_tick, 0.995, "myth_decay vẫn là hằng tiền-P2");
        assert_ne!(g.scar_decay_per_tick, 0.995, "scar_decay vẫn là hằng tiền-P2");
    }

    /// Mặc định của sink là genome thắng cuộc của search Task 9b, không phải trọng tâm
    /// cửa sổ đo ở Task 4 nữa (Task 4 chỉ cấp CẬN cho search, không cấp giá trị mặc định).
    ///
    /// `(0.030719800418673737, 2.3390024979827944)` — hạng 1/1000 trial (fix round 1), xem
    /// docs/superpowers/specs/2026-08-06-genome-calibration-results.md.
    #[test]
    fn test_entropy_sink_defaults_to_the_calibrated_genome() {
        let g = KernelGenome::default();
        assert_eq!(g.entropy_sink_rate, 0.030719800418673737);
        assert_eq!(g.entropy_order_coupling, 2.3390024979827944);
    }

    /// Bất biến `λ > drift`, đo Ở CẤP ZONE — cấp mà kernel thật sự chạy.
    ///
    /// Bản trước so `g.entropy_sink_rate > ENTROPY_DRIFT_PER_TICK`, tức `0.0307 > 0.003`:
    /// hai hằng, luôn đúng, không thể đỏ. Tệ hơn, nó đặt TÊN cho một bất biến rộng hơn thứ
    /// nó kiểm. `zone_params::derive` nhân λ_base với `1 + (u·2−1)·param_spread`, nên λ
    /// thật của một zone thấp tới `λ_base·(1 − param_spread)`. Với genome hiện hành đó là
    /// `0.0307 × 0.1351 = 0.004150`, chỉ 1.38× drift — sát hơn hai bậc so với con số mà
    /// assertion cũ khoe. Zone nào rơi xuống dưới drift sẽ ghim lại ở trần 1.0 mà không
    /// test nào biết.
    ///
    /// Ở đây kiểm CẢ HAI: cận dưới dạng đóng, và λ thật của 500 zone dẫn qua `derive`.
    #[test]
    fn test_every_zone_keeps_its_sink_rate_above_drift() {
        let g = KernelGenome::default();
        let drift = crate::constants::ENTROPY_DRIFT_PER_TICK;

        let worst_case = g.entropy_sink_rate * (1.0 - g.param_spread);
        assert!(
            worst_case > drift,
            "cận dưới per-zone λ_base·(1−param_spread) = {} <= drift {} → zone nghèo sink nhất \
             ghim lại ở trần 1.0 (λ_base {}, param_spread {})",
            worst_case,
            drift,
            g.entropy_sink_rate,
            g.param_spread
        );

        for z in 0..500u32 {
            let zp = crate::zone_params::ZoneParams::derive(&g, 42, z);
            assert!(
                zp.sink_rate > drift,
                "zone {}: λ thật {} <= drift {} → H* = drift/λ >= 1, zone này ghim trần",
                z,
                zp.sink_rate,
                drift
            );
        }
    }

    /// HỒI QUY R4, ĐÃ ĐẢO CHIỀU theo quyết định của chủ dự án ở vòng review cuối:
    /// state_vector cũ (thiếu 5 khoá P2) phải deserialise thành công và nhận genome ĐÃ
    /// HIỆU CHUẨN cho những khoá thiếu — không phải 0.0, cũng không phải hằng tiền-P2.
    ///
    /// So với `KernelGenome::default()` chứ không với literal: nếu ai đó gắn lại
    /// `#[serde(default = "…")]` riêng cho một field, hai vế lệch nhau và test đỏ. Đó là
    /// đúng thứ regression cần chặn — bản cũ so với literal `0.5`/`0.995`/`0.0` nên nó
    /// khoá chặt CHIỀU NGƯỢC LẠI với quyết định.
    #[test]
    fn test_legacy_genome_json_deserialises_to_the_calibrated_defaults() {
        let legacy = r#"{
            "diffusion_rate": 0.05,
            "entropy_coefficient": 1.0,
            "mutation_rate": 0.05,
            "attractor_gravity": 1.0,
            "complexity_bonus": 1.0
        }"#;
        let g: KernelGenome = serde_json::from_str(legacy).expect("genome cũ phải đọc được");
        let d = KernelGenome::default();

        // Năm khoá CÓ trong JSON giữ nguyên giá trị đã ghi.
        assert_eq!(g.diffusion_rate, 0.05);
        assert_eq!(g.entropy_coefficient, 1.0);
        assert_eq!(g.mutation_rate, 0.05);
        assert_eq!(g.attractor_gravity, 1.0);
        assert_eq!(g.complexity_bonus, 1.0);

        // Năm khoá THIẾU lấy genome đã hiệu chuẩn.
        assert_eq!(g.param_spread, d.param_spread);
        assert_eq!(g.myth_decay_per_tick, d.myth_decay_per_tick);
        assert_eq!(g.scar_decay_per_tick, d.scar_decay_per_tick);
        assert_eq!(g.entropy_sink_rate, d.entropy_sink_rate);
        assert_eq!(g.entropy_order_coupling, d.entropy_order_coupling);

        assert_ne!(
            g.entropy_sink_rate, 0.0,
            "λ = 0 là hành vi tiền-P2: entropy ghim lại ở trần 1.0"
        );
        assert_ne!(
            g.scar_decay_per_tick, 0.0,
            "decay = 0 xoá sạch sổ scar ngay tick đầu"
        );
    }
}
