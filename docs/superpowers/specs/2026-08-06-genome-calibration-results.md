# Genome calibration results — P2 Task 9

## Command

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo run --release -p worldos-core --bin calibrate -- --trials 200 --ticks 2000 --seeds 3 2>/dev/null' > /tmp/calibration.json
```

`--trials 200 --ticks 2000 --seeds 3` — the exact parameters named in the plan. `--search-seed`
was left at its default (`20260806`), so the 200 sampled trials are reproducible from this
command alone. World seeds swept are `1, 2, 3` (`--seeds 3` means "use seeds 1..=3", per
`bin/calibrate.rs`). Each of the 200 sampled genomes plus the baseline genome is scored by
averaging `J` across all 3 world seeds on an 8-zone ring, 2000 ticks each — 603 total 2000-tick
simulations.

**The `"baseline"` row is *not* reproducible from this command alone once this document's own
commit lands.** `main()` scores `KernelGenome::default()` as the baseline — and this task's
commit changes that default to the Rank 1 genome. Run this exact command today, on the commit
that adopts the results below, and it will report `baseline J = 1.463870` (the new default
scoring itself) and 0% improvement, not the numbers in this document. To reproduce the baseline
row as recorded here, either check out the parent commit
(`51f22161c907f9cfa97c18eddb40b3ef853ecd16`, the tip just before this task's commit) before
running the command, or construct the baseline genome by hand from the ten literal values pinned
in the "Baseline" section below and score it directly — do not rely on `KernelGenome::default()`
after this commit to mean "the pre-Task-9 genome."

Wall clock: the search itself completed in **~3 seconds** once the release binary was built (the
binary was already built from Task 8; a from-scratch `cargo build --release` adds under a minute).
The 20–40 minute estimate in the plan assumed a much heavier per-trial cost than this workload
actually has — 8 zones × 2000 ticks × 3 seeds × 201 genomes is small enough that a release-mode
Rust binary clears it in single-digit seconds.

## Baseline

The `"baseline"` key scores the **pre-Task-9 hand-set default** genome
(`diffusion_rate=0.05, entropy_coefficient=1.0, mutation_rate=0.05, attractor_gravity=1.0,
complexity_bonus=1.0, entropy_sink_rate=0.013, entropy_order_coupling=6.0, param_spread=0.5,
myth_decay_per_tick=0.995, scar_decay_per_tick=0.995` — the Task 4/5 measured-window centre,
which was the default before this task ran):

| metric | value |
|---|---|
| `J` | **1.033624** |
| `zone_diversity` | 0.003279 |
| `temporal_variance` | 0.000258 |
| `event_density` | 50.000 |
| `phase_entropy` | 0.2103 |
| `collapsed_to_uniform` | false |

## Top 5 genomes

Sorted descending by `J`, out of 200 sampled trials (search seed `20260806`).

**Caveat on the quality columns below (`zone_diversity`, `temporal_variance`, `event_density`,
`phase_entropy`, `collapsed_to_uniform`):** `score_genome()` in `bin/calibrate.rs` averages `J`
across all 3 world seeds, but assigns `last = q` on every loop iteration and returns whichever
`TrajectoryQuality` belongs to the **last seed scored (world seed 3 only)** — it is not a 3-seed
mean. So `J` itself is a genuine 3-seed average, but every other column beside it in this section
is single-seed evidence. This is `bin/calibrate.rs` code from Task 8, not changed by this task,
but it is worth flagging loudly here because the Rank-1-vs-Rank-2 comparison below leans on
exactly these columns ("~4x the zone_diversity, ~116x the temporal_variance") — that comparison
is one seed vs one seed, sitting next to a three-seed-averaged `J`.

### Rank 1 — J = 1.463870 (chosen)

```json
{"diffusion_rate":0.009175294225266074,"entropy_coefficient":1.8089468600656422,"mutation_rate":0.27814293630741943,"attractor_gravity":2.578022185522073,"complexity_bonus":0.1034788822503393,"entropy_sink_rate":0.022781002717350465,"entropy_order_coupling":3.5670404511065126,"param_spread":0.3776987784130651,"myth_decay_per_tick":0.9941942613670013,"scar_decay_per_tick":0.9934446445101702}
```

| metric | value |
|---|---|
| `zone_diversity` | 0.005615 |
| `temporal_variance` | 0.000271 |
| `event_density` | 56.000 |
| `phase_entropy` | 0.3138 |
| `collapsed_to_uniform` | false |

### Rank 2 — J = 1.419295

```json
{"diffusion_rate":0.00955132816797007,"entropy_coefficient":0.7367493497127953,"mutation_rate":0.0326541309404154,"attractor_gravity":0.8982503213317465,"complexity_bonus":2.218694852693498,"entropy_sink_rate":0.027405179664586554,"entropy_order_coupling":3.1409008775617355,"param_spread":0.8922370786931706,"myth_decay_per_tick":0.9940537263735643,"scar_decay_per_tick":0.9945429977831313}
```

| metric | value |
|---|---|
| `zone_diversity` | 0.022551 |
| `temporal_variance` | 0.031406 |
| `event_density` | 401.000 |
| `phase_entropy` | 0.3692 |
| `collapsed_to_uniform` | false |

### Rank 3 — J = 1.158198

```json
{"diffusion_rate":0.1424370924184333,"entropy_coefficient":1.4169298050786117,"mutation_rate":0.03862004373417555,"attractor_gravity":1.84012986427943,"complexity_bonus":0.4540522387871293,"entropy_sink_rate":0.008744234245968707,"entropy_order_coupling":10.783613586349036,"param_spread":0.548665689457709,"myth_decay_per_tick":0.9852993028068139,"scar_decay_per_tick":0.9843597058611563}
```

| metric | value |
|---|---|
| `zone_diversity` | 0.001820 |
| `temporal_variance` | 0.000249 |
| `event_density` | 51.000 |
| `phase_entropy` | -0.0000 |
| `collapsed_to_uniform` | false |

### Rank 4 — J = 1.129945

```json
{"diffusion_rate":0.14171473984945337,"entropy_coefficient":1.1752865035513942,"mutation_rate":0.08987623912875094,"attractor_gravity":1.0921622077897815,"complexity_bonus":1.990264226026437,"entropy_sink_rate":0.007985762769123722,"entropy_order_coupling":13.736659302147007,"param_spread":0.7530469885223913,"myth_decay_per_tick":0.990159351092487,"scar_decay_per_tick":0.9926246910829291}
```

| metric | value |
|---|---|
| `zone_diversity` | 0.001934 |
| `temporal_variance` | 0.000255 |
| `event_density` | 44.000 |
| `phase_entropy` | -0.0000 |
| `collapsed_to_uniform` | false |

### Rank 5 — J = 1.117442

```json
{"diffusion_rate":0.06676700822227315,"entropy_coefficient":0.6404522031916104,"mutation_rate":0.2885334409144367,"attractor_gravity":0.2637099261563548,"complexity_bonus":0.4871965956076686,"entropy_sink_rate":0.019425730593509796,"entropy_order_coupling":3.6730609457638126,"param_spread":0.5882490752638376,"myth_decay_per_tick":0.9867081385147087,"scar_decay_per_tick":0.9837198719449801}
```

| metric | value |
|---|---|
| `zone_diversity` | 0.002290 |
| `temporal_variance` | 0.000237 |
| `event_density` | 44.000 |
| `phase_entropy` | -0.0000 |
| `collapsed_to_uniform` | false |

## Improvement computation

Both baseline and winner have **positive** `J`, so the percentage improvement is unambiguous —
no sign-flip case to reason about:

```
improvement = (J_winner - J_baseline) / J_baseline
            = (1.463870 - 1.033624) / 1.033624
            = 0.430246 / 1.033624
            = 0.416250...
            ≈ +41.6%
```

**+41.6% ≥ the 20% acceptance bar (roadmap §3).** No second run at `--trials 500` was needed.

## Genome chosen

**Rank 1** — the top-ranked genome by `J` — was adopted as the new `KernelGenome::default()`.
This is the genome the search itself judged best; no override was applied.

### Why not Rank 2, despite it looking more "alive"

Before finalizing, Rank 2 was checked as a deliberate alternative: it scores only ~3% lower on
`J` (1.419295 vs 1.463870) but has ~4x the `zone_diversity` and ~116x the `temporal_variance` of
Rank 1 in the calibration harness (single-seed columns — see the caveat above) — on paper,
closer to what the two quarantined heterogeneity tests (below) are trying to measure. Both
genomes were run against those two tests directly (temporarily, not committed) to check whether
the "more alive" genome actually helps:

| test | Rank 1 (chosen) | Rank 2 (rejected alternative) | pre-calibration baseline |
|---|---|---|---|
| `test_zone_entropy_stays_heterogeneous_across_seeds` (seeds passing / 10, need ≥8) | 0/10 | 2/10 | 1/10 |
| `test_equilibrium_depends_on_organisation` (ragged − ordered gap, need > 0.05) | 0.0174 | 0.0103 | 0.0358 |

Rank 2 does beat Rank 1 on the first metric (2/10 vs 0/10) but **neither clears the acceptance
threshold on either test**, and Rank 2 is *worse* than Rank 1 on the second metric while also
scoring lower `J`.

**Fix round 1 correction: it is not just that neither genome resolves the quarantined tests — `J`
itself actively penalises the mechanism those tests need, and that is the specific, mechanical
reason Rank 1 outscored Rank 2.** `is_cascade_or_shock()` in `quality.rs` counts
`Famine`/`Riots`/`Collapse`/`Crisis` (4 of its 8 matched `SimEvent` variants) as cascade events —
these are exactly the events cascade-phase bifurcation emits, the same mechanism named in
`test_zone_entropy_stays_heterogeneous_across_seeds`'s own `#[ignore]` note as the one seed's real
source of spatial diversity. `objective()`'s only channel for `event_density` is a two-sided log
penalty around a target of 20/1000 ticks:

```
ratio = (event_density + 1) / (target_event_density + 1)
density_term = w.event_density * -|ln(ratio)|

Rank 1: event_density=56.0  → ratio=57/21=2.7143  → density_term = -|ln(2.7143)| = -0.9985
Rank 2: event_density=401.0 → ratio=402/21=19.143  → density_term = -|ln(19.143)| = -2.9518

Rank 2 pays 2.9518 - 0.9985 = 1.9533 points more density penalty than Rank 1,
while the total J gap between them is only 1.463870 - 1.419295 = 0.044575.
```

Rank 2 — the one genome of the top 5 that doubled the spatial-heterogeneity pass rate — lost by
~0.045 while carrying ~1.95 points of *extra* penalty for the very event burst that heterogeneity
requires. **Remove the density term from `objective()` and Rank 2 outscores Rank 1 outright**
(`J` without the density term: Rank 1 ≈ 2.4624, Rank 2 ≈ 4.3711). The earlier draft of this
section said `J` "does not directly reward bifurcation" — true but too soft; the mechanism is
that `J` actively *penalises* bifurcation's measurable side effect, and that penalty, not some
neutral indifference, is what discarded the more heterogeneous genome.

There is a second, independent gap in `objective()`, worth recording separately because it means
the fix isn't just "reweight the density term." `phase_shannon_entropy()` — the function backing
`ObjectiveWeights::phase_entropy`, `J`'s only other term that looks like it could reward zone
heterogeneity — computes Shannon entropy over `z.state.phase`, which is `CivilizationPhase`
(Tribal/Agrarian/Kingdom/…). The mechanism the quarantined test needs is `z.state.cascade_phase`
(`CascadePhase`: Normal/Famine/Riots/Collapse) — a *different field*, named explicitly in that
test's own `#[ignore]` note. So `J` contains **no term at all** that reads `cascade_phase`
diversity across zones; the one term shaped like it might is measuring an unrelated field.

Combined, these two findings mean the outcome above was not an unlucky roll of the search: `J`
as currently defined structurally selects against the mechanism the quarantined tests need, on
top of not measuring it. **Do not re-run `bin/calibrate` against the current `objective()`
expecting a different top-ranked genome to move these two tests — it will not, by construction.**
The project owner has decided to fix the objective function in a follow-up task (adding a term
that reads `cascade_phase` and/or reweighting `event_density`'s penalty against the
`Famine`/`Riots`/`Collapse`/`Crisis` subset specifically); this section is the diagnosis that
follow-up task should build on.

Rank 1 remains the adopted genome. Neither Rank 1 nor Rank 2 clears either quarantined threshold,
so there is no secondary win available to trade the primary, already-passing acceptance criterion
(`J` +41.6% ≥ 20%) away for by picking Rank 2 instead — but the reason Rank 2 lost is now stated
correctly: `J`'s own construction, not an absence of reward.

## Adoption

`KernelGenome::default()` in `engine/worldos-core/src/types.rs`, `KernelMutationService::DEFAULT_GENOME`
in `backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php`, and
`GenomeDefaultParityTest::RUST_DEFAULTS` in
`backend/tests/Unit/Simulation/GenomeDefaultParityTest.php` were all updated to the Rank 1
genome's 10 values in the same commit. `GenomeDefaultParityTest` (all 3 assertions) passes.

**Superseded during the final review wave — see the correction below.** At adoption time the
serde field-default functions `default_param_spread()`, `default_myth_decay()`,
`default_scar_decay()` in `types.rs` were left unchanged, still returning the pre-P2 constants
(`zone_params::DEFAULT_PARAM_SPREAD = 0.5`, `scar_ledger::MYTH_DECAY_PER_TICK = 0.995`,
`scar_ledger::SCAR_DECAY_PER_TICK = 0.995`), on the reasoning that they answer "what did an old
saved universe mean by these missing fields," a different question from "what should a brand-new
universe start with."

**That reading was reversed, and those three functions no longer exist.** The final review wave
found C1: `transport_http.rs` — the transport production actually runs, since
`docker-compose.prod.yml` points `SIMULATION_ENGINE_GRPC_URL` at `http://engine:50052` — declared
only 5 of the 10 genome fields and filled the rest from prost's `Default`, i.e. all zeros. That
made "missing genome key" mean three different things on three different paths. The project owner
ruled one law across all of them: **a missing genome key takes the CALIBRATED value.** `KernelGenome`
now carries a container-level `#[serde(default)]` that delegates to `KernelGenome::default()`, the
three per-field functions were deleted, and `zone_params::DEFAULT_PARAM_SPREAD` /
`scar_ledger::{SCAR,MYTH}_DECAY_PER_TICK` lost their last consumer and were deleted too — their
pre-P2 values (0.5 / 0.995 / 0.995) survive in doc comments at those sites.

So old universes **do** get the new dynamics, deliberately. That is also the only reading under
which `SnapshotManager::SCHEMA_VERSION = 3` and the frontend's 2→3 boundary warning mean anything:
they exist precisely because the semantics changed for universes already running. The rationale
above ("changing them would silently change replayed behaviour") no longer applies — the change is
intended, and the schema-version bump is how it is announced rather than made silent.

## Golden master re-baseline

`engine/worldos-core/tests/golden_master.rs` **must** rebaseline here, because
`local_update.rs`, `diffusion.rs`, and `cascade.rs` all fall back to `world.genome.clone()
.unwrap_or_default()` when a `WorldConfig` doesn't carry an explicit genome — which is exactly
the golden-master fixture's setup. Changing `KernelGenome::default()` changes the fixture's
simulated dynamics from tick 0.

| | hash |
|---|---|
| old `EXPECTED_HASH` | `11869452112373297537` |
| new `EXPECTED_HASH` | `13556804797699116348` |

## Post-adoption: the two quarantined tests

Both were re-run after adopting the Rank 1 genome as default. **Neither passes.** Both remain
`#[ignore]`d — this is a real, reported result, not a gap in the work.

### `tests/heterogeneity.rs::test_zone_entropy_stays_heterogeneous_across_seeds`

Needs spatial entropy variance > 0.05 on ≥ 8 of 10 seeds. Result: **0/10** (down from 1/10 before
this task).

```
seed 1: var=0.011611 min=0.0234 max=0.3507 sci=0.921 global_entropy=0.142 phases=[Normal x8]
seed 2: var=0.000907 min=0.0169 max=0.1067 sci=0.965 global_entropy=0.053 phases=[Normal x8]
seed 3: var=0.002158 min=0.0204 max=0.1515 sci=0.953 global_entropy=0.067 phases=[Normal x8]
seed 4: var=0.001428 min=0.0427 max=0.1701 sci=0.946 global_entropy=0.080 phases=[Normal x8]
seed 5: var=0.002152 min=0.0266 max=0.1765 sci=0.949 global_entropy=0.076 phases=[Normal x8]
seed 6: var=0.000126 min=0.0176 max=0.0474 sci=0.980 global_entropy=0.033 phases=[Normal x8]
seed 7: var=0.000153 min=0.0196 max=0.0540 sci=0.980 global_entropy=0.033 phases=[Normal x8]
seed 8: var=0.001191 min=0.0228 max=0.1259 sci=0.946 global_entropy=0.072 phases=[Normal x8]
seed 9: var=0.001325 min=0.0320 max=0.1401 sci=0.957 global_entropy=0.061 phases=[Normal x8]
seed 10: var=0.001185 min=0.0130 max=0.1067 sci=0.957 global_entropy=0.055 phases=[Normal x8]
```

All 10 seeds stay in `CascadePhase::Normal` for all 8 zones throughout — no phase bifurcation
occurred with this genome. This matches exactly what the task brief warned: the prior
measurement (Task 5) found the one seed that cleared the spatial threshold was the one seed
whose zones split across cascade phases, so phase bifurcation — not the sink parameters — drives
that diversity. Rank 1's `entropy_order_coupling` (3.567, lower than the old default's 6.0)
and its particular `diffusion_rate`/`param_spread` combination did not happen to trigger phase
splits on any of these 10 seeds.

This is not a coincidental miss. As detailed under "Why not Rank 2" above, `objective()`
penalises the cascade events bifurcation produces (`event_density`'s log penalty hits
`Famine`/`Riots`/`Collapse`/`Crisis` directly) and has no term that reads `cascade_phase` at all
(`phase_shannon_entropy()` reads the unrelated `CivilizationPhase` field). A genome search
against the current `J` will not reliably find bifurcating genomes even though the search space
covers the dimensions that can cause bifurcation — `J` was never given a way to notice it, and
actively costs a genome for the side effect.

### `src/systems/local_update.rs::test_equilibrium_depends_on_organisation`

Needs the ragged-zone equilibrium entropy to exceed the ordered-zone equilibrium by > 0.05.
Result: ragged = 0.09606672557360306, ordered = 0.07866369433269671, **gap = 0.017403** (down
from 0.0358 before this task).

```
zone tổ chức kém (0.09606672557360306) không khác zone tổ chức tốt (0.07866369433269671)
— cân bằng không phụ thuộc trạng thái
```

Consistent with the note already in that test's `#[ignore]` message: the `order =
clamp(structured/base, 0, 1)` step converges both zones toward the same organisation fraction
regardless of starting `structured_mass`, so the two zones differ mainly in transient
trajectory, not in steady state. Rank 1's lower `entropy_order_coupling` (3.567 vs the old
default's 6.0) narrows the gap further rather than widening it. Fixing this needs to touch
`structured_mass`'s own dynamics (extraction/decay), which is outside the scope of this search —
the search tunes the genome, not the equations.

## Test suite after adoption

```
$ cargo test --workspace   # (12 test binaries)
test result: ok. 123 passed; 0 failed; 1 ignored ...   (worldos-core lib)
test result: ok. 5 passed; 0 failed; 0 ignored ...     (calibrate bin)
test result: ok. 3 passed; 0 failed; 0 ignored ...     (entropy_equilibrium_grid)
test result: ok. 3 passed; 0 failed; 0 ignored ...     (golden_master, rebaselined)
test result: ok. 1 passed; 0 failed; 1 ignored ...     (heterogeneity)
test result: ok. 22/0/2/13/0/0/0 across the remaining worldos-core/worldos-grpc/worldos-rules binaries
```

Totals: **172 passed / 0 failed / 2 ignored** — identical counts to the pre-task baseline (172
passed / 0 failed / 2 ignored). No test newly broke and no test newly un-ignored; the two
quarantined tests are still exactly the same two, for the reasons measured above.

```
$ php artisan test --filter=GenomeDefaultParityTest
Tests: 3 passed (33 assertions)
```

---

# Round 2 — P2 Task 9b: objective fixed, genome recalibrated

Everything above this line documents the **Task 9** round and is left unedited as the
historical record. This section supersedes it: the objective function it was produced with
had two measured defects, so its `J` numbers are not comparable to the ones below.

## What Task 9b measured before changing anything

A `--probe` mode was added to `bin/calibrate` (it reuses `sample_genome` and `score_genome`,
so the probe walks the *exact* search distribution the calibration walks). For each sampled
genome it also runs the two quarantined acceptance tests' own fixtures verbatim —
`heterogeneity_score()` replicates `tests/heterogeneity.rs` (10 seeds, `max_cascade = 4`,
8-zone ring, 2000 ticks, variance at the final tick, threshold 0.05) and
`organisation_gap()` replicates `local_update::tests::test_equilibrium_depends_on_organisation`
(single zone, no neighbours, bare `state.tick()`, `structured_mass` 20 vs 80).

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && \
  ./target/release/calibrate --probe --trials 1000 --ticks 2000 --seeds 3' > probe_a.tsv
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && \
  ./target/release/calibrate --probe --trials 1000 --ticks 2000 --seeds 3 --search-seed 777001' > probe_b.tsv
```

2000 genomes total across two independent search seeds; ~70 s per 1000 trials.

### Q1 — the real `event_density` distribution, and where 20 sits in it

| | search seed 20260806 | search seed 777001 |
|---|---|---|
| min | 31.0 | 31.0 |
| p10 | 45.0 | 43.0 |
| median | 446.8 | 540.5 |
| p90 | 2203.1 | 2216.2 |
| max | 3881.0 | 3777.0 |
| **trials below `target_event_density = 20.0`** | **0 / 1000** | **0 / 1000** |

`20.0` lies **below the entire realizable range**, on both seeds. The "two-sided" penalty
`-|ln((d+1)/(target+1))|` is therefore monotone decreasing across every point the search can
reach — in practice it says only "fewer events is better."

And it is the **largest** term in `J`. Decomposing all 1000 trials at their measured inputs:

| term | min | median | max | range |
|---|---|---|---|---|
| `diversity` | +0.0008 | +0.0596 | +1.2424 | 1.24 |
| `temporal` | +0.7963 | +3.0000 | +3.0000 | 2.20 (saturated above the median) |
| **`density`** | **−5.2196** | **−3.0569** | **−0.4212** | **4.80** |
| `phase` | −0.0000 | −0.0000 | +0.8705 | 0.87 |

This is the Task 7 lesson inverted: there a term was too *small* to be heard at real
magnitudes; here one is large enough to drown the other three.

### Q2 — `event_density` vs the heterogeneity score

Linear correlation is near zero and slightly negative (Pearson −0.154 / −0.123 on the two
seeds; Spearman −0.109 / −0.091). The real relationship is an **inverted U**, which a linear
coefficient hides:

| `event_density` decile | mean het_pass (of 10) | mean het_var | mean non-density part of `J` |
|---|---|---|---|
| [31, 45] | 0.04 | 0.00070 | 1.11 |
| [45, 51] | 0.28 | 0.00352 | 1.38 |
| [60, 105] | 0.26 | 0.00400 | 2.30 |
| **[105, 445]** | **0.36** | **0.00643** | **3.42** |
| [448, 883] | 0.27 | 0.00424 | 3.36 |
| [1148, 1693] | 0.07 | 0.00129 | 3.25 |
| [2217, 3881] | 0.02 | 0.00076 | 3.24 |

Both tails are measurably bad, so a two-sided penalty is justified — but its anchor has to be
inside the hump, and 20 is far below the lower edge of the data.

The last column is the load-bearing one for choosing the new anchor: the sum of `J`'s three
**non-density** terms rises from 1.11 to a plateau of ~3.3–3.5 and peaks at 3.509 in the
log-bin centred on `ed_geo = 361`. So the low side is already penalised by the other terms
(mostly `temporal_variance`), and the high side is penalised by nothing else at all.

### Q3 — cascade-phase diversity vs the heterogeneity score — **hypothesis refuted**

The Task 9b plan's premise was that `J` needed a term rewarding `cascade_phase` diversity.
The data rejects it on two independent grounds:

| | seed 20260806 | seed 777001 |
|---|---|---|
| Pearson(`cascade_phase_entropy`, het_pass) | **−0.178** | **−0.146** |
| Spearman(`cascade_phase_entropy`, het_pass) | **−0.122** | **−0.106** |
| Pearson(`cascade_phase_entropy`, `event_density`) | **+0.984** | **+0.983** |
| Spearman(`cascade_phase_entropy`, `event_density`) | **+0.995** | **+0.994** |

1. It is **not a new axis** — it is `event_density` in different units. Adding it to `J`
   would have been a relabelled loosening of the density term.
2. It correlates with the **wrong sign** against the score it was meant to reward.

Meanwhile `phase_entropy` — the `CivilizationPhase` field the Task 9 diagnosis dismissed as
"an unrelated field" — is the **strongest rank predictor of heterogeneity variance in the
whole measured set** (Spearman **+0.691** / **+0.656**), ahead of `zone_diversity`
(+0.505 / +0.549). And `J` itself was **positively** correlated with the heterogeneity score
(Spearman +0.456 / +0.418 on het_pass, +0.646 / +0.601 on het_var) under the *old* objective.

**The Task 9 diagnosis was therefore wrong at the population level.** It generalised from
n = 2 (Rank 1 vs Rank 2). `J` did not "actively penalise the mechanism"; it had a badly
anchored density term that cost high-event genomes, which is a different and smaller claim.

**No `cascade_phase_entropy` term was added to `objective()`.** The metric is kept on
`TrajectoryQuality` and reported by `bin/calibrate` purely as a diagnostic, so this negative
result stays re-checkable.

## What changed

### 1. `target_event_density`: 20.0 → 313.0

313.0 is the **geometric mean of the measured distribution** (2000 pooled samples). Independent
cross-check: `J`'s non-density terms peak at `ed_geo = 361`, within 15%. Two different
derivations — one purely distributional, one purely internal to the objective — land in
300–360.

The penalty was deliberately **left symmetric**. The data shows the asymmetry is already
supplied by the other terms (they fall off below the target and are flat above it); making the
density term asymmetric as well would double-count the low side. This is the opposite of the
direction the Task 9b plan suggested, and the table in Q2 is why.

Caveat recorded in the code: this constant is a property of the measured *search space*, not a
physical constant. Changing the bounds in `sample_genome` obliges a re-measurement.

### 2. `B_SCAR_DECAY` lower bound: 0.98 → 0.9930

Found while validating the first search: the unconstrained winner
(`scar_decay_per_tick = 0.98017`) turned `scar_ledger::tests::test_strong_scars_outlive_weak_ones`
**red**. That test asserts an intensity-1.0 scar is still > 0.1 after 299 pure-decay ticks —
`d^299 > 0.1`, i.e. `d > 0.992329`. The Task 8 search bound started at 0.98, so **63.2% of the
sampled range produced genomes that break an already-green engine test**, and nothing caught it.

The search must not propose points outside the feasible region — the same principle as the
existing Euler-stability and λ/κ-wedge couplings. `test_sampled_scar_decay_keeps_strong_scars_in_living_memory`
in `bin/calibrate.rs` now guards it, reconstructing the condition independently rather than
reading the constant.

### 3. `zone_params::tests::test_params_stay_within_multiplier_band` — stale test corrected

It hardcoded the band as `[0.5x, 1.5x]`, correct only while `param_spread` was the constant
`DEFAULT_PARAM_SPREAD = 0.5`. Since Task 2 made it the 8th genome dimension with search bounds
`[0.0, 1.0]`, the test failed for every genome with `param_spread > 0.5` even though `derive()`
was correct — and for the then-current genome (`0.3777`) it asserted a band *wider* than the
real one, i.e. it was weaker than it should have been. It now derives the band from
`g.param_spread` and also covers `sink_rate`. Bite-checked: pinning `derive()` back to a
literal `0.5` now fails the test, which the old version could not detect.

## Search results

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && \
  cargo run --release -p worldos-core --bin calibrate -- --trials 1000 --ticks 2000 --seeds 3'
```

Baseline row = the **Task 9 genome**, scored by the **new** objective: `J = 0.842714`.
The same genome won at both `--trials 200` and `--trials 1000`.

| rank | `J` | `event_density` | `zone_diversity` | `temporal_variance` | `phase_entropy` | `cascade_phase_entropy` |
|---|---|---|---|---|---|---|
| **1 (chosen)** | **3.713221** | 1034.0 | 0.032665 | 0.074660 | 0.5803 | 0.152676 |
| 2 | 3.608251 | 518.0 | 0.019849 | 0.042214 | 0.3869 | 0.073733 |
| 3 | 3.544640 | 416.0 | 0.015567 | 0.031033 | 0.3869 | 0.058676 |
| 4 | 3.477519 | 431.5 | 0.010644 | 0.041571 | 0.3692 | 0.065025 |
| 5 | 3.341589 | 783.0 | 0.019512 | 0.064644 | 0.5438 | 0.114485 |
| *baseline (Task 9 genome)* | *0.842714* | *56.0* | *0.005615* | *0.000271* | *0.3138* | *0.007610* |

Rank 1, adopted:

```json
{"diffusion_rate":0.007502435500062972,"entropy_coefficient":1.8127075739240304,"mutation_rate":0.02934905167352998,"attractor_gravity":1.5659595174906036,"complexity_bonus":1.2935979652903693,"entropy_sink_rate":0.030719800418673737,"entropy_order_coupling":2.3390024979827944,"param_spread":0.8649165706270756,"myth_decay_per_tick":0.9959050654845132,"scar_decay_per_tick":0.9930560938647486}
```

`(3.713221 − 0.842714) / 0.842714 = +340.6%`. **This number must not be compared to Task 9's
+41.6%** — the objective's scale changed, so only within-round comparisons mean anything. Both
values in the ratio are computed by the same (new) `objective()`, which is what makes the
ratio itself valid.

## The rank-1 / rank-4 tension — stated, not resolved silently

Rank 4 (`J = 3.477519`, 6.3% below the winner) **makes
`test_equilibrium_depends_on_organisation` pass** — verified by actually adopting it and
running the test, not inferred. Measured `org_gap = 0.05115` against a threshold of 0.05.

| | rank 1 (adopted) | rank 4 (alternative) |
|---|---|---|
| `J` | 3.713221 | 3.477519 (−6.3%) |
| `test_zone_entropy_stays_heterogeneous_across_seeds` | 3/10 | 1/10 |
| `test_equilibrium_depends_on_organisation` | 0.000537 (fail) | **0.05115 (pass)** |

Rank 1 was kept, for three stated reasons: choosing rank 4 would select a genome by a criterion
outside the objective function this task just spent its effort justifying; the margin over the
threshold is only 2.3%, and that test's own `#[ignore]` note identifies a structural cause
(`order = clamp(structured/base, 0, 1)` converging regardless of initial `structured_mass`)
that a lucky genome papers over rather than fixes; and rank 4 is worse on the other quarantined
criterion (1/10 vs 3/10). **This is a project-owner call, and the numbers to make it are above.**

## The two quarantined tests, after adoption

Both re-run with the adopted genome. **Neither passes; both stay `#[ignore]`d**, with
`#[ignore]` reasons rewritten to the numbers below.

### `test_zone_entropy_stays_heterogeneous_across_seeds` — 3/10 (was 0/10, need ≥ 8)

```
seed 1: var=0.003653  seed 2: var=0.125719 ✓  seed 3: var=0.068761 ✓  seed 4: var=0.000709
seed 5: var=0.143483 ✓ seed 6: var=0.000272  seed 7: var=0.000315  seed 8: var=0.044153
seed 9: var=0.002449  seed 10: var=0.000551
```

Improved from 0/10 (Task 9) and 1/10 (pre-calibration). But the decisive new fact is that
**this criterion is unreachable by genome search at all**: across the 2000 probed genomes the
ceiling was 4/10 (seed 20260806) and 5/10 (seed 777001), with **zero** genomes at ≥ 8/10 and
exactly 1 of 2000 whose 10-seed mean variance cleared 0.05 (at 0.050092). An objective function
optimising this metric *directly* would still top out around 4–5/10. Reaching 8/10 requires
changing the dynamics — diffusion strength versus differentiating sources — not the genome and
not `J`.

### `test_equilibrium_depends_on_organisation` — gap 0.000537 (was 0.0174, need > 0.05)

```
ragged = 0.2848724648920361, ordered = 0.284335197842051, gap = 0.000537
```

A **regression**: 0.0358 (Task 5) → 0.0174 (Task 9) → 0.000537 (Task 9b). Unlike the criterion
above, this one *is* reachable — 40/1000 probed genomes (4.0%) clear 0.05, up to 0.13823, and
rank 4 clears it at a 6.3% `J` cost. See the tension section above.

## Golden master re-baseline

Required for the same reason as Task 9: the fixture carries no explicit genome, so
`local_update.rs` / `diffusion.rs` / `cascade.rs` fall back to `KernelGenome::default()` and
the dynamics change from tick 0.

| | hash |
|---|---|
| old `EXPECTED_HASH` (Task 9) | `13556804797699116348` |
| new `EXPECTED_HASH` (Task 9b) | `18441526644796869125` |

## Genome default sources synchronised

Six, not the four the plan listed — `types.rs` also carries two pinning tests that the plan did
not enumerate:

1. `engine/worldos-core/src/types.rs` — `impl Default for KernelGenome`
2. `engine/worldos-core/src/types.rs` — `genome_tests::test_new_dimensions_default_to_the_calibrated_values`
3. `engine/worldos-core/src/types.rs` — `genome_tests::test_entropy_sink_defaults_to_the_calibrated_genome`
4. `backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php` — `DEFAULT_GENOME`
5. `backend/tests/Unit/Simulation/GenomeDefaultParityTest.php` — `RUST_DEFAULTS`
6. `engine/worldos-core/tests/golden_master.rs` — `EXPECTED_HASH`

The serde field-default functions `default_param_spread()` / `default_myth_decay()` /
`default_scar_decay()` **were deleted in the final review wave**, and a seventh source joined the
list: `engine/worldos-grpc/src/transport_http.rs`, which had been carrying only 5 of the 10
dimensions. `KernelGenome` now takes a container-level `#[serde(default)]`, so a missing genome
key deserialises to the calibrated value on every path — see the correction in the Adoption
section for why that reversal was made, and what it means for pre-P2 universes.

## Test suite after adoption

```
$ cargo test --workspace
176 passed / 0 failed / 2 ignored     (was 172 / 0 / 2)
```

The four added tests are `quality::tests::test_cascade_phase_entropy_reads_cascade_phase_not_civilization_phase`,
`quality::tests::test_cascade_phase_entropy_is_zero_when_uniform_and_bounded`,
`quality::tests::test_target_event_density_lies_inside_the_measured_range`, and
`calibrate::tests::test_sampled_scar_decay_keeps_strong_scars_in_living_memory`. The two
ignored tests are the same two as before.

```
$ php artisan test --filter=GenomeDefaultParityTest
Tests: 3 passed (33 assertions)
```

---

## Round 2, fix round 1 — invariant windows derived from *every* assertion

Round 2 above shipped a defect of exactly the kind it was created to fix. It is corrected
here, and the numbers it produced are re-measured rather than assumed.

### The defect: half an invariant

`scar_ledger::tests::test_strong_scars_outlive_weak_ones` makes **two** assertions. Round 2
derived only the second:

| assertion | condition | bound |
|---|---|---|
| `assert!(scars[0].intensity > 0.1)` | `1.0·d^299 > 0.1` | `d > 0.1^(1/299) = 0.992329` |
| `assert_eq!(scars.len(), 1)` — the weak 0.05 scar must fall under `SCAR_MIN_INTENSITY` | `0.05·d^299 < 0.02` ⟺ `d^299 < 0.4` | `d < 0.4^(1/299) = 0.996940` |

The feasible window is **`(0.992329, 0.996940)`** — bounded on *both* sides. Round 2 shipped
`B_SCAR_DECAY = (0.9930, 0.9995)`, which leaves **39.4%** of the sampled range violating the
assertion it missed — **worse than the 13.1%** the old `(0.98, 0.9995)` bound violated on that
same condition. Nothing was red only because the adopted genome happened to land inside.

`B_MYTH_DECAY` had the same shape and the same escape:
`test_myth_belief_fades_without_new_revelations` runs 999 decay ticks with no revelations and
requires `< 0.5`, i.e. `d < 0.5^(1/999) = 0.999306` — and the bound topped out at 0.9995.

### Windows verified by measurement, not only algebra

A throwaway scan (`tests/zz_tmp_invariant_scan.rs`, deleted after use) swept both dimensions on
a 0.0005 grid, running the real fixtures:

```
scar_decay:  0.99200 → FAIL (intensity 0.090571)   0.99250 → pass (0.105299)
             0.99650 → pass (n = 1)                0.99700 → FAIL (n = 2)
myth_decay:  0.99900 → pass (m = 0.368063)         0.99950 → FAIL (m = 0.606758)
```

The grid brackets both analytic endpoints exactly. A 9×9 joint sweep confirmed
`test_repeated_revelations_sustain_myth` adds no further constraint, and that `myth_decay` has
no lower bound within `[0.98, 0.9995]`.

### Bounds now, with their margins stated in outcome space

Rule: each bound is inset so the **asserted quantity** keeps ≥ 10% headroom against its own
threshold.

| constant | value | asserted quantity at that bound | threshold | headroom |
|---|---|---|---|---|
| `SCAR_DECAY_MIN` | 0.9928 | strong scar = 0.115250 | > 0.1 | +15.2% |
| `SCAR_DECAY_MAX` | 0.9965 | weak scar = 0.017527 | < 0.02 | −12.4% |
| `MYTH_DECAY_MAX` | 0.9990 | myth = 0.368063 | < 0.5 | −26.4% |

They now live in **`scar_ledger.rs`**, next to the tests that imply them, not in
`bin/calibrate.rs` — they are engine invariants, and `bin/calibrate.rs` references them.
`GrpcRequestBuilder`-style drift is prevented by guards that reconstruct each condition
independently rather than comparing against the constants.

### The re-probe: process failure real, numbers unmoved

Round 2 changed a search bound without re-measuring, contradicting its own recorded warning.
Both probes were re-run on the corrected space (2 × 1000 trials).

| quantity | round 2 | fix round 1 |
|---|---|---|
| `event_density` min / max | 31.0 / 3881.0 | **31.0 / 3881.0** |
| trials below 20.0 | 0 / 2000 | **0 / 2000** |
| geometric mean | 313.4 | **313.35** |
| non-density peak | `ed_geo = 361` | **`ed_geo = 361.2`, nonJ = 3.5093** |
| het_pass ceiling (seed A / B) | 4 / 5 | **4 / 5** |
| genomes at ≥ 8/10 | 0 | **0** |
| `org_gap > 0.05` (seed A / B) | 40 / 23 per 1000 | **40 / 23 per 1000** |

Column-by-column over the 1000 paired rows of seed A:

```
event_density   differ in    0/1000 rows
het_pass        differ in    0/1000 rows
het_var         differ in    0/1000 rows
org_gap         differ in    0/1000 rows
zone_diversity  differ in  677/1000 rows
j               differ in  986/1000 rows
```

So `scar_decay`/`myth_decay` move `zone_diversity` (via `myth_belief`, one of its four fields)
and therefore `J`, but are **dynamically decoupled** from event density and from both
quarantined metrics on these fixtures. The re-measure was necessary — and it exonerated every
distribution-derived number, which is why the test literals `[31.0, 3881.0]` and the `#[ignore]`
ceilings are unchanged. They are now re-verified rather than assumed.

### `target_event_density`: 313.0 → 361.0, and a sensitivity measurement

The load-bearing argument is the peak of `J`'s own non-density terms at `ed_geo = 361.2`, which
is internal to the objective. The geometric mean (313.35) is the **weaker** argument and is now
presented as a cross-check only: `-|ln(·)|` is L1 in log-space, whose optimal centre is the
**median** (474.2), and the distribution is strongly bimodal (p25 = 54 vs median = 447), so no
single centre statistic is meaningful alone.

Because those three candidates span 51%, the search was re-run at all three:

| target | winner `J` | winning genome |
|---|---|---|
| 313.0 | 3.714098 | identical in all 10 dimensions |
| **361.0** | **3.856349** | identical |
| 474.0 | 4.128019 | identical |

**The anchor choice does not change the outcome** — only `J`'s scale. 361.0 was adopted because
it is the argument that actually carries the conclusion.

### Adopted genome

Same trial as round 2; only the two dimensions whose bounds changed differ.

```json
{"diffusion_rate":0.007502435500062972,"entropy_coefficient":1.8127075739240304,"mutation_rate":0.02934905167352998,"attractor_gravity":1.5659595174906036,"complexity_bonus":1.2935979652903693,"entropy_sink_rate":0.030719800418673737,"entropy_order_coupling":2.3390024979827944,"param_spread":0.8649165706270756,"myth_decay_per_tick":0.9954972432926025,"scar_decay_per_tick":0.99283193035378}
```

| | round 2 | fix round 1 |
|---|---|---|
| `myth_decay_per_tick` | 0.9959050654845132 | 0.9954972432926025 |
| `scar_decay_per_tick` | 0.9930560938647486 | 0.99283193035378 |
| other 8 dimensions | — | unchanged |

`J = 3.856349` versus the Task 9 genome at **`J = 0.700462`** under the same final objective
(+450.5%). Still not comparable to Task 9's own `+41.6%`.

### The production path was worse than the search path

`KernelMutationService::mutate()` scales each dimension by a factor in `[0.8, 1.2]` and clamped
only to `[0.001, 5.0]`. Measured: a fork produced `scar_decay_per_tick = 0.86674` — a violation
far outside anything the search ever proposed. The search was guarded in round 2; the
*production* path was not, and no test named the constraint. Both are guarded now
(`KernelMutationService::{SCAR_DECAY_MIN, SCAR_DECAY_MAX, MYTH_DECAY_MIN, MYTH_DECAY_MAX}`),
with `GenomeDefaultParityTest::test_mutate_never_escapes_the_decay_invariant_windows`
reconstructing the conditions independently.

### Quarantined tests — unchanged, re-verified

| test | round 2 | fix round 1 | threshold |
|---|---|---|---|
| `test_zone_entropy_stays_heterogeneous_across_seeds` | 3/10 | **3/10** | ≥ 8/10 |
| `test_equilibrium_depends_on_organisation` | 0.000537 | **0.000537** | > 0.05 |

Identical to the digit, as the 0/1000 column diff predicts. Both remain `#[ignore]`d; no
threshold touched. The rank-4 tension persists: rank 4 (`J = 3.527607`, now **−8.5%**) still
clears `org_gap = 0.05115` and still turns that test green.

### Golden master

Moved once more, because the adopted genome changed in two dimensions.

| | hash |
|---|---|
| round 2 | `18441526644796869125` |
| **fix round 1** | **`3536483372854442860`** |

### Suite

```
cargo test --workspace     177 passed / 0 failed / 2 ignored     (round 2: 176 / 0 / 2)
php artisan test --filter=GenomeDefaultParityTest    5 passed (111 assertions)   (was 3)
```

---

# Task 9c — the `temporal` term: measured, reshaped, and found inert

Task 9b's write-up flagged that `3·tanh(tv·2000)` is bit-identical `3.0` for more than half the
search space. Task 9c was created to un-saturate it. **Measurement refused that instruction**, and
what it found instead is below.

## The measured `temporal_variance` distribution

`--probe`, 2 independent search seeds × 1000 trials × 3 world seeds = **6000 measurements**
(the probe now emits per-seed `tv`, so these are observations, not per-genome averages).

| percentile | `tv` | sd(entropy over time) = √tv |
|---|---|---|
| p0 | 1.2974e-4 | 0.0114 |
| p5 | 1.7861e-4 | 0.0134 |
| p10 | 1.9544e-4 | 0.0140 |
| p25 | 2.5736e-4 | 0.0160 |
| p30 | 3.1850e-4 | 0.0179 |
| p35 | 6.8040e-4 | 0.0261 |
| **p40** | **8.9934e-3** | 0.0948 |
| p50 | 6.6884e-2 | 0.2586 |
| p75 | 1.2341e-1 | 0.3513 |
| p95 | 1.4962e-1 | 0.3868 |
| p100 | 1.7017e-1 | 0.4125 |

Span: **3.07 decades**. Both search seeds agree to three significant figures at every percentile.

**The distribution is bimodal with a deep valley, not a continuum.** Log-histogram density
(0.1-decade bins) peaks at 760 in the bin at `2.0e-4` and 1313 in the bin at `1.26e-1`, and falls
to **16–30** across `2e-3 … 1e-2`. Only 9.97% of mass lies in `[3.2e-4, 9.0e-3]`.

**A label correction, because later tasks read this.** The upper mode is called "the high mode",
not "the living cluster". Its `sd(entropy)` is ≈ 0.35 on a `[0,1]` variable — a floor-to-ceiling
sweep. That is the **entropy-saturation regime** this plan pinned two commits ago, not
straightforwardly "living". The adopted genome finishes four of eight zones at exactly
`entropy = 1.0`. Knee placement is unaffected — the knee sits three decades below — but nothing
here should be read as evidence that the high mode is desirable.


This is why a single linear scale has now failed twice in opposite directions: no `tanh(k·tv)`
resolves a 3-decade bimodal range. `k = 2000` saturates from p40 up; `k = 20` resolves the top but
flattens the bottom; the reviewer's suggested `k = 200–400` saturates from p40 up **as well**
(`3·tanh(200 × 0.031) = 2.99999`), so it would not have fixed the reported defect.

## What the floor of the distribution actually is — it *is* a frozen world

The brief asked whether the floor resembles a frozen world or whether the whole reachable range is
already lively. It is the former, decisively. The lowest-`tv` genome of 2000, run on the standard
8-zone ring for 2000 ticks:

- final entropy per zone `[0.030, 0.027, 0.020, 0.017, 0.019, 0.025, 0.023, 0.027]` — every zone
  pinned at the entropy floor
- spatial spread **0.013**, mean |Δentropy| per tick **6.1e-4**
- `event_density` 33, `zone_diversity` 2.6e-4, `phase_entropy` **exactly 0**,
  `collapsed_to_uniform` **true**

So the freeze-guard does have something to guard against inside the feasible region.

### The boundary, anchored from two sides by evidence that is not `temporal_variance`

Sweeping `ring(n, seed)`, n ∈ {4,5,8} × seed ∈ {1,2,3,5,7,9,11,17,42}, 2000 ticks, under the
adopted genome, and classifying by spatial entropy spread, `phase_entropy` and |Δentropy|/tick:

| `tv` | spatial spread | `phase_entropy` | \|Δe\|/tick | `ed` | verdict |
|---|---|---|---|---|---|
| 1.36e-4 (search floor genome) | 0.013 | 0.000 | 6.1e-4 | 33 | frozen |
| 1.81e-4 `ring(8,7)` | 0.047 | 0.000 | 9.9e-4 | 36 | frozen |
| **1.901569e-4 `ring(5,7)`** | 0.042 | 0.000 | 1.3e-3 | 25 | **frozen ceiling** |
| **9.954947e-4 `ring(4,42)`** | 0.411 | 0.314 | 1.5e-3 | 26 | **living floor** |
| 1.38e-3 `ring(5,5)` | 0.453 | 0.279 | 5.1e-3 | 84 | living |
| 7.25e-3 `ring(8,11)` | 0.927 | 0.387 | 6.7e-3 | 164 | living |
| 7.47e-2 `ring(8,3)` (adopted) | 0.701 | 0.580 | 1.9e-2 | 1034 | living |

**Exactly two markers classify at the boundary**: spatial spread (0.042 vs 0.411) and
`phase_entropy` (0.000 vs 0.314). `|Δe|/tick` separates across the whole ladder but reads 1.3e-3
vs 1.5e-3 at the two anchors — no classifying work there. And `phase_entropy` is **not
independent of `J`**: it is the `phase` term at weight 1.5, which is part of why the temporal term
turns out inert.

Corroborated independently on all 6000 observations by `collapsed_to_uniform` (which reads
*spatial* diversity and never touches `tv`): collapse rate 0.89 at `10^-4.0`, 0.53 at `10^-3.8`,
falling to 0.03–0.15 from `10^-2.6` up. That detector is noisy — it still fires 7–8% inside the
high mode — so it is a cross-check, not the anchor.

## The reference point the scale was derived from is stale by 800×

Task 7 solved `3·tanh(k · 1.83e-4) = 1.0` for `k = 2000`, where `1.83e-4` was `ring(5,9)`, called
"the weakest measured living trajectory."

**Re-measured under the current default genome, `ring(5,9)` gives `1.47e-1`** — 800× higher. The
default genome has changed three times since Task 7 (Task 9, Task 9b round 0, Task 9b fix
round 1); the anchor moved and nobody re-read it.

Worse: **`1.83e-4` is not a living magnitude *under the current genome*.** Every fixture still
producing it (`ring(8,7)` 1.81e-4, `ring(5,7)` 1.90e-4) is frozen by both boundary markers. The
qualifier is load-bearing: Task 9b §6's baseline row (Task 9's genome, same fixture) has
`tv = 0.000271` with `phase_entropy = 0.3138` — living, yet below the knee, scoring 0.33/3.0. The
`tv` ↔ alive mapping is **genome-dependent**, so the knee is valid under today's
`KernelGenome::default()`, not as a property of the dynamics. The scale
2000 was tuned so that a *dead* world collects 1.05 of a 3.0 term.

## The instruction to un-saturate is refuted by measurement

Within the high mode (`tv > 1e-3`, n = 1197 genomes), higher `tv` is **worse** on every
criterion this project tracks:

| | Pearson | Spearman |
|---|---|---|
| `tv` vs het_pass | −0.2284 | **−0.1764** |
| `tv` vs het_var | −0.3056 | **−0.2459** |
| `tv` vs org_gap | −0.0586 | −0.1392 |
| `tv` vs the other three terms of `J` combined | −0.0473 | −0.0371 |

Twelve candidate forms were scored exactly over all 2000 genomes (the probe now emits
`nonJ` + per-seed `tv`, so `J'(f) = nonJ + mean_s f(tv_s)` is exact, not approximated). **Ten of
twelve pick the identical winner.** The only two with real gradient in the high mode —
`3·tanh(20·tv)` and `3·tanh(8·tv)` — pick a **different and worse** genome:

| form | winner `tv` | winner het_pass | top-20 mean het_pass |
|---|---|---|---|
| current / new / removed / 8 others | 0.07466 | **3/10** | 1.30–1.80 |
| `3·tanh(20·tv)` | 0.13990 | 0/10 | 0.90 |
| `3·tanh(8·tv)` | 0.13990 | 0/10 | 0.70 |

A monotone-increasing term with gradient at the top would reward what the data says is
neutral-to-harmful. **Saturation across the high mode is correct behaviour for a guard.**

## The term is inert at the argmax — measured, not assumed

Setting the temporal weight to zero and re-ranking all 2000 genomes:

- the winner is **unchanged** (same genome, same 10 dimensions)
- the best frozen-cluster genome ranks **541 / 2000**, 1.79 `J` behind the winner
- **zero** frozen genomes appear in the top 500

The other three terms already separate the clusters by 1.79 at their closest approach. The
temporal term adds ~2.9 on top of a margin that already exists.

**Kept anyway**, and the reasoning is stated so it can be overruled: spec §4 R1 is a requirement,
not an optimisation; its cost is zero (the winner is identical with and without it); the R1
counterexample is a *dynamics* regression (force `entropy = 0.1 + 0.1·i`), not a genome the search
can propose, and search bounds are edited nearly every task. A guard that does not currently bind
is still a guard. What was *not* acceptable was leaving it shaped so that a frozen world collects
36% of it.

## Decision: log-scale sigmoid, knee anchored from both sides

```rust
const TEMPORAL_KNEE: f64      = 4.35e-4;   // √(1.901569e-4 × 9.954947e-4) = 4.3509e-4
const TEMPORAL_LOG_WIDTH: f64 = 0.45;      // ln(9.954947e-4/4.35e-4) / atanh(0.95) = 0.45196

temporal_term = w.temporal * 0.5 * (1.0 + (ln(tv / TEMPORAL_KNEE) / TEMPORAL_LOG_WIDTH).tanh())
```

Log-scale because the reachable range is 3.07 decades; two-sided anchoring because that is the
thing this term got wrong twice.

### Contribution at the measured percentiles, against the other terms

| percentile | `tv` | **new** | old `3·tanh(2000tv)` |
|---|---|---|---|
| p0 | 1.2974e-4 | **0.0138** | 0.7614 |
| p5 | 1.7861e-4 | **0.0563** | 1.0283 |
| p25 | 2.5736e-4 | **0.2653** | 1.4208 |
| p30 | 3.1850e-4 | **0.6004** | 1.6886 |
| p35 | 6.8040e-4 | **2.6386** | 2.6297 |
| p40 → p100 | ≥ 8.99e-3 | **3.0000** | 3.0000 |

| term | range p5–p95 | range full |
|---|---|---|
| `diversity` (w = 4.0) | 0.50 | 1.27 |
| `density` (w = 1.0) | 1.87 | 2.42 |
| `phase` (w = 1.5) | 0.58 | 0.87 |
| **`temporal` (w = 3.0)** | **2.94** | **2.93** |

The brief asked for amplitude "comparable to diversity and phase, neither drowning nor drowned."
The honest answer is that the comparison does not apply to this term, and the reason is the whole
finding: **inside the region the search chooses between (top-50 by `J`), the term's range is
0.000 by design**, against density 1.87, phase 0.58, diversity 0.50. Its 2.93 full-range is a
*disqualification* amplitude for a frozen world, not a ranking amplitude between living ones.

`w.temporal = 3.0` unchanged — it was not re-derived because it does not affect the outcome, and
another point-tune is exactly what this task exists to stop.

## Bite-checks

The brief asked two questions. Both answered by breaking the code and observing red.

**Q1 — does removing the term turn a test red?** Yes, three of them.

**Q2 — does the term have non-zero gradient at the magnitudes the search actually produces?**
**No — and it must not.** This is the question Task 7 answered wrongly, and the correct answer is
the opposite of what the brief expected. The numeric proof requested (two top-region genomes whose
`J` differs *because* of the temporal term) **cannot be produced, and should not be**: over 2000
genomes, ranking by `nonJ` alone yields the same winner, and the two forms that do create such a
difference select a genome scoring 0/10 instead of 3/10 on the heterogeneity criterion.

| # | change | observed |
|---|---|---|
| **A** | `temporal` weight → 0 | **3 FAILED** — living-vs-frozen, frozen/living separation, top-region flatness |
| **B** | revert to `3·tanh(2000·tv)` (the shipped form) | **FAILED** — *"thế giới ĐÓNG BĂNG mạnh nhất đo được (tv = 1.901569e-4) vẫn ăn 1.0889 điểm temporal"* |
| **C** | reviewer's suggested `3·tanh(300·tv)` | **2 FAILED** — frozen world still takes 0.1710, and the top region varies by 6.9e-6 |
| **D** | un-saturate as the brief asked: `3·tanh(20·tv)` | **3 FAILED** — top region varies by **1.701**, and the measured living floor drops to 0.0597/3 |
| **E** | knee → 2.75e-4 (the old form's effective knee) | **FAILED** — frozen world takes 0.4875 |
| **F** | width → 1.0 (transition spills out of the measured valley) | **2 FAILED** — frozen world takes 0.4813 |

Bite-check **B** is the important one: the form that shipped from Task 9b fails the new test.

## Search result — the genome does not change

```
cargo run --release -p worldos-core --bin calibrate -- --trials 1000 --ticks 2000 --seeds 3
```

| rank | `J` | `tv` | `ed` |
|---|---|---|---|
| **1 = baseline (adopted, unchanged)** | **3.856349** | 0.074660 | 1034.0 |
| 2 | 3.652100 | 0.042214 | 518.0 |
| 3 | 3.603505 | 0.031033 | 416.0 |
| 4 | 3.527607 | 0.041571 | 431.5 |
| 5 | 3.485042 | 0.064644 | 783.0 |

The winner is the incumbent default genome, bit-identical in all 10 dimensions, and `J` is
unchanged to six decimals (3.856349) — because the term equals 3.0 at the winner under both the old
and the new form. Identical at `--trials 200`.

**No genome source was touched. The golden master was NOT re-baselined** — it stays at
`3536483372854442860`. `target_event_density = 361.0` is untouched; nothing measured here
contradicts it.

## Quarantined tests — identical, as an unchanged genome requires

| test | Task 9b | **Task 9c** | threshold |
|---|---|---|---|
| `test_zone_entropy_stays_heterogeneous_across_seeds` | 3/10 | **3/10** | ≥ 8/10 |
| `test_equilibrium_depends_on_organisation` | 0.000537 | **0.000537** | > 0.05 |

```
seed 1: 0.003653   seed 2: 0.125719 ✓  seed 3: 0.068761 ✓  seed 4: 0.000709
seed 5: 0.143483 ✓ seed 6: 0.000272    seed 7: 0.000315    seed 8: 0.044153
seed 9: 0.002449   seed 10: 0.000551
ragged = 0.2848724648920361, ordered = 0.284335197842051, gap = 0.000537
```

No threshold touched. Both remain `#[ignore]`d. The 4–5/10 measured ceiling on the heterogeneity
criterion stands; nothing in this task could have moved it and nothing was expected to.

## Suite

```
cargo test --workspace     180 passed / 0 failed / 2 ignored     (Task 9b: 177 / 0 / 2)
```

Three tests added, all in `quality::tests`:
`test_temporal_term_separates_the_measured_frozen_ceiling_from_the_measured_living_floor`,
`test_temporal_term_is_flat_across_the_measured_top_region`,
`test_temporal_term_is_monotone_finite_and_zero_at_zero`.

## Probe instrumentation added

`score_genome` previously returned only the **last** seed's `TrajectoryQuality` while `j` was the
mean over three, so no probe column could reconstruct `J` and every "how much does this term
contribute" figure carried unmeasurable error. It now returns all seeds, and `--probe` emits
`nonJ` (all terms except temporal, averaged over seeds), per-seed `tv_all`, per-seed `collapsed`,
and the genome JSON. Reconstruction error over 2000 trials: **1.06e-6**. This is what made the
twelve-form comparison exact rather than indicative.

---

# Fix round 1

## Finding 1 — the probe's `nonJ` still subtracted the old form. Confirmed, and worse than stated.

`calibrate.rs` computed `non_j` by subtracting `w.temporal * (tv * 2000.0).tanh()` — a **copy** of
the formula, correct when written and never updated when `objective()` changed shape. The review
called this the same class of defect as the stale `1.83e-4` anchor. It is exactly that: a derived
quantity referencing a form that has since moved.

Measured magnitude of the error, over the 2000-genome probe:

| where | \|new form − old form\| |
|---|---|
| at the winner (`tv = 0.07466`) | **3.5e-10** |
| max inside the frozen cluster | **1.1577** (review estimated ~1.05) |

So the column was near-perfect exactly where nobody needed it and wrong by up to 1.16 in the one
region this task studies — and report §10 advertised it as reusable.

**No measurement in round 0 was invalidated.** Both probe runs were produced by a binary in which
`objective()` used `3·tanh(2000·tv)` *and* `non_j` subtracted `3·tanh(2000·tv)`, so `nonJ` was the
correct three-term sum at collection time. That was luck of ordering, not design.

**Fixed structurally, not numerically.** `pub fn temporal_term(temporal_variance, w) -> f64` now
lives in `quality.rs`; `objective()` and the probe both call it. One formula, two call sites.

Validated on fresh 2000-genome probes: `max |nonJ + temporal_term(tv) − j| = 1.083e-6`.

And pinned, so it cannot recur silently —
`test_removing_the_temporal_term_removes_all_temporal_dependence` asserts `objective() −
temporal_term()` is invariant in `temporal_variance` across `tv ∈ [1e-30, 1e6]`.

## Finding 2 — my anchor carried the same drift exposure. Correct; claim softened and closed.

`TEMPORAL_KNEE` is a constant in `tv` units, derived from two fixtures **under today's default
genome**, and all three round-0 tests hardcoded the anchors. Nothing re-measured them.

**The review's counterexample is right and it is in this plan's own data.** Task 9b §6's baseline
row — Task 9's genome on the same 8-zone fixture — measures `tv = 0.000271` with
`phase_entropy = 0.3138`: living by the very marker used to classify, yet below the knee, scoring
**0.33 / 3.0**.

So the claim is corrected everywhere it appears, in the report, in the spec, and in the doc
comments on `TEMPORAL_KNEE`:

> ~~`1.83e-4` was never a living world~~ → **`1.83e-4` is not a living magnitude *under the current
> genome*.** The `tv` ↔ alive mapping is genome-dependent; the knee is valid under today's
> `KernelGenome::default()`, not as a property of the dynamics.

**And the loop Task 7 left open is now closed.**
`test_the_measured_anchors_still_straddle_the_knee_under_the_default_genome` **measures** both
anchors under `KernelGenome::default()` every run and asserts each is still on its own side of the
knee, with `phase_entropy` still `0` and `> 0` respectively, and each `tv` still matching the
constant recorded in the doc. A genome change that invalidates the anchor now turns something red
instead of passing silently — which is precisely what did *not* happen across the three genome
changes since Task 7.

## Finding 3 — a two-sided form was never tried. Correct; tried now; conclusion holds.

The review is right that round 0's evidence supported only "a monotone-increasing gradient at the
top is wrong", not the stronger "flat at the top is correct", because all twelve candidates were
monotone non-decreasing while the underlying relationship is an inverted U.

**First, the peak located properly.** Round 0's decile table put the het optimum near 0.43; at
half-decade resolution it is far sharper:

| `tv` bin (half-decade) | n | mean het_pass | mean het_var | mean org_gap |
|---|---|---|---|---|
| 1.00e-4 | 347 | 0.000 | 0.00018 | 0.01493 |
| 3.16e-4 | 108 | 0.037 | 0.00128 | 0.02696 |
| 1.00e-3 | 37 | 0.216 | 0.00501 | 0.01976 |
| **3.16e-3** | 102 | **0.716** | **0.00834** | 0.00923 |
| 1.00e-2 | 172 | 0.302 | 0.00463 | 0.01008 |
| 3.16e-2 | 496 | 0.254 | 0.00412 | 0.00492 |
| 1.00e-1 | 738 | 0.079 | 0.00162 | 0.00289 |

A pronounced inverted U peaking at `tv ≈ 3.2e-3` — the valley's upper edge, exactly where the
review predicted a two-sided term should peak.

**Twelve two-sided candidates**, scored exactly over all 2000 genomes: log-Gaussian bumps (peaks
2.2e-3 / 7.1e-3 / 2.2e-2 / 5e-2 × widths 1.0–2.5), plateaus with a ceiling (`4.35e-4 … 7e-3 / 3e-2
/ 7e-2`), and two-sided log-L1 in **the same shape as the density term** (`−c·|ln(tv/peak)|`).

| form | winner `tv` | winner het_pass | winner org_gap | top-20 mean het |
|---|---|---|---|---|
| **shipped sigmoid (monotone)** | 0.07923 | **3/10** | 0.00054 | 1.30 |
| removed | 0.07923 | **3/10** | 0.00054 | 1.80 |
| bump peak 2.2e-2 / 5.0e-2 (s = 1.5) | 0.07923 | **3/10** | 0.00054 | 1.20–1.25 |
| bump peak 7.1e-3 (s = 1.0 / 1.5) | 0.06228 | 2/10 | 0.00040 | 0.80–1.00 |
| bump peak 7.1e-3 (s = 2.5) | 0.06028 | 2/10 | 0.00138 | 1.30 |
| logL1 peak 7.1e-3 (c = 0.5) | 0.06028 | 2/10 | 0.00138 | 1.50 |
| logL1 peak 2.2e-2 (c = 1.0) | 0.06342 | 2/10 | 0.00018 | 1.25 |
| logL1 peak 7.1e-3 (c = 1.0) | 0.04286 | 1/10 | 0.01019 | 0.95 |
| bump peak 2.2e-3, all three plateaus | 0.02569 | **0/10** | 0.00020 | 0.30–0.95 |

**No two-sided form picks a better genome.** The ones peaked at the measured het optimum — the
data-derived choice — pick 0/10 to 2/10. The only two-sided forms that keep 3/10 are those peaked
so high (2.2e-2, 5e-2) that they are effectively monotone across the region that matters.

**And the adversarial case, because "no form in the family I chose" is a weak claim.** The best
het_pass anywhere in 2000 genomes is 5/10 (`tv = 0.052649`, `nonJ = +0.4745`); the objective's
winner is `nonJ = +0.8563` at `tv = 0.079225`, a gap of **0.3819**. A bump peaked *exactly* at the
5/10 genome's `tv`, swept across widths:

| width `s` | term@5/10-genome − term@winner | winner het_pass | winner `tv` |
|---|---|---|---|
| 1.50 | 0.1093 | 3/10 | 0.07923 |
| 0.80 | 0.3669 | 3/10 | 0.07923 |
| 0.50 | 0.8518 | 2/10 | 0.08411 |
| 0.30 | 1.8136 | 2/10 | 0.08411 |
| 0.20 | 2.6280 | 1/10 | 0.09021 |
| 0.15 | 2.9266 | 2/10 | 0.09540 |
| 0.05 | 3.0000 | 2/10 | 0.09540 |

At widths too broad to clear 0.3819 it cannot promote the 5/10 genome; at widths narrow enough,
some *other* genome is promoted further. **It is never selected at any width.** A term built to
select a predetermined genome would not have worked even as cheating — which is the strongest
available form of the answer.

**Conclusion unchanged, now on evidence that supports it.** Flat above the knee is retained, and
the two-sided result is recorded on
`test_temporal_term_is_flat_across_the_measured_top_region` so the next reader finds it there.

## Framing and numeric corrections

- **"live cluster" → "high mode"** throughout report and spec. Its `sd(entropy)` ≈ 0.35 on a
  `[0,1]` variable is a floor-to-ceiling sweep — the **entropy-saturation regime** this plan pinned
  two commits ago, not straightforwardly "living". The adopted genome finishes four of eight zones
  at exactly `entropy = 1.0`. Knee placement is unaffected (three decades below); the label was
  misleading in a document later tasks read.
- **Two boundary markers, not three.** `|Δe|/tick` reads **1.3e-3 vs 1.5e-3** at the two anchors —
  it does no classifying work there and is no longer billed as evidence. It separates across the
  whole ladder (6.1e-4 at the floor vs 1.9e-2 at the adopted genome); that is a different claim.
- **`phase_entropy` is not independent of `J`** — it is the `phase` term at weight 1.5. Stated
  wherever it is used as a marker, and it partly explains the inertness finding: a frozen world has
  already forfeited ~0.87 via `phase` before `temporal` says anything.
- **Frozen-cluster share is 30%, not 36%.** 36% was the mass below `1e-3`, which is inside the
  valley. Below p30 = 3.185e-4: **30%**; valley: **10%**; high mode: **60%**. Round 0's commit body
  totalled 101%.
- **Three genome changes since Task 7**, not two: Task 9, Task 9b round 0, Task 9b fix round 1.

## Bite-checks added this round

| # | change | observed |
|---|---|---|
| **G** | `TEMPORAL_KNEE` 4.35e-4 → 2.0e-3 (drifts above the living-floor anchor) | **4 FAILED**, including the new anchor test — *"thế giới SỐNG yếu nhất … chỉ nhận 0.1292/3"* |
| **H** | `objective()` grows a second `tv`-dependent term `temporal_term` does not know | **2 FAILED** — *"nonJ phụ thuộc temporal_variance: tại tv = 0.000001 cho 2.4961515135592403 thay vì 2.496151413559241"* |

Round 0's six bite-checks (A–F) all still bite.

## Verification

The adopted genome **did not change** — Finding 3's candidates all lost, so there was nothing to
escalate.

```
cargo run --release --bin calibrate -- --trials 1000 --ticks 2000 --seeds 3
  baseline J = 3.856349, winner J = 3.856349, winner genome == baseline (all 10 dimensions)

cargo test --workspace                              182 passed / 0 failed / 2 ignored
                                                    (round 0: 180 / 0 / 2)
php artisan test --filter=GenomeDefaultParityTest   5 passed (111 assertions)
```

Two tests added: `test_removing_the_temporal_term_removes_all_temporal_dependence` and
`test_the_measured_anchors_still_straddle_the_knee_under_the_default_genome`. Golden master
untouched at `3536483372854442860`. Quarantined tests unchanged at 3/10 and 0.000537; no threshold
touched. No PHP file changed, so Pint had nothing to run on.

## What this round taught me

Round 0's central finding was that a derived constant had been anchored to a reference point that
later moved, with nothing to detect the drift. I then wrote a probe column anchored to a formula
that moved within the same task, and a knee anchored to two fixtures with nothing to detect *their*
drift — and hardcoded those fixtures into the very tests that were supposed to guard them.

The pattern I documented and the pattern I reproduced are the same one, one level down. The
generalisable rule is not "re-measure your anchors"; it is **anchors must be re-measured by
something that runs, or they are decoration**. That is what the new anchor test does, and it is the
only reason the next genome change will be noisy rather than silent.
