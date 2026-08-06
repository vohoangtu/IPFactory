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

The serde field-default functions `default_param_spread()`, `default_myth_decay()`,
`default_scar_decay()` in `types.rs` were **left unchanged** — they still return the pre-P2
constants (`zone_params::DEFAULT_PARAM_SPREAD = 0.5`, `scar_ledger::MYTH_DECAY_PER_TICK = 0.995`,
`scar_ledger::SCAR_DECAY_PER_TICK = 0.995`). Those functions exist only to reconstruct legacy
`state_vector` JSON that predates the five P2 genome dimensions; they answer "what did an old
saved universe mean by these missing fields," which is a different question from "what should a
brand-new universe start with," and calibration only answers the latter. Changing them would
silently change the replayed behaviour of every pre-P2 universe still in the database.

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
