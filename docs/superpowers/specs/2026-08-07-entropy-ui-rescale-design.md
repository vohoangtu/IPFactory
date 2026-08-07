# Entropy UI rescale — design

Date: 2026-08-07
Branch (planned): `feat/worldos-entropy-ui-rescale`, cut from `main` at the P2 merge (`597a3db`)

## Why this exists, and why its premise had to be rebuilt first

`.dev_status.md` closed P2 with an item flagged **PHASE RIÊNG CẦN LÀM SỚM**: the live entropy UI
still reads the old scale. Its diagnosis was that entropy now "lives in `[0.02, 0.31]` on most
seeds", so `entropyTone` (`>0.7 = danger`, `<0.3 = cyan`) would read **permanently safe** where it
used to read permanently alarmed, and the two charts pinned to `domain={[0,1]}` would squash the
line into the bottom third.

**That diagnosis was measured wrong, and this design starts by correcting it.** The `[0.02, 0.37]`
figure comes from P2 Task 5, whose genome was the measured centre of the λ×κ grid — not the final
Task 9b genome that actually ships. P2's own preamble warns that several of its intermediate
numbers were overturned by later tasks and that only measurements carrying their method should be
trusted; the "act soon" note reused a superseded one.

Re-measured on 2026-08-07 against the shipping default genome, real kernel, ring of 8 zones
(the `tests/heterogeneity.rs` fixture, so the numbers line up with the table already recorded
there), no Ruler macro-agent:

| tick | 100 | 250 | 500 | 1000 | 1500 | 2000 | 3000 |
|---|---|---|---|---|---|---|---|
| seed 1 | 0.102 | 0.130 | 0.157 | 0.242 | 0.747 | 0.925 | 0.943 |
| seed 8 | 0.103 | 0.108 | 0.104 | 0.119 | 0.163 | 0.843 | 0.954 |
| seed 6 | 0.063 | 0.060 | 0.057 | 0.048 | 0.035 | 0.031 | 0.015 |

The real behaviour is a **late phase transition**, not a low-sitting equilibrium. Eight of ten
seeds hold somewhere around 0.05–0.15 for roughly a thousand ticks, then climb to the 0.93–0.97
ceiling and stay there. Two (seeds 6 and 7) go the other way, decaying to ~0.015–0.024. A Ruler
delays the transition without preventing it (1 Ruler across 8 zones at strength 0.5: seeds 3 and 5
still collapse by tick 3000); Rulers everywhere at strength 1.0 drive entropy to approximately zero.

Three of the four premises therefore do not survive:

- `domain={[0,1]}` is **not wrong about the range**. Entropy uses nearly all of `[0, 1]` — just not
  at the same time.
- `entropyTone > 0.7 = danger` **still fires, and still means the right thing**. The ceiling is heat
  death; red is correct there. It is not unreachable.
- The real defect is **resolution in the low regime**: while entropy lives in 0.01–0.15 (sci ≈ 0.98,
  a healthy world), a `[0, 1]` axis compresses every bit of movement into the bottom 15% of the
  frame, and the gauge sits still on cyan while the system creeps toward its transition.
- And nothing **forewarns** the transition: the system goes from 0.16 to 0.84 in roughly 500 ticks,
  so the gauge jumps cyan → danger with nothing in between.

## Assumption stated deliberately, not overlooked

This design renders a system in which 8/10 seeds run to the entropy ceiling and stay. If that
transition is a dynamics defect rather than intended behaviour, a better UI only makes it easier to
see — it fixes nothing in the kernel. The project owner chose to proceed with display work rather
than stop and investigate the transition; that investigation remains open, and this document is not
evidence that the dynamics were reviewed and found sound.

## Two numbers, and how they were chosen

### Axis

`entropyAxisDomain(values) -> [0, max(0.05, dataMax × 1.15)]`, pinned to exactly `1.0` when
`dataMax >= 0.99`.

The `0.05` floor keeps a healthy world (entropy ~0.02) from being magnified into a noise-looking
sawtooth. Pinning at the ceiling keeps "we are at the ceiling" legible as such, instead of being
normalised away into an ordinary-looking chart.

### Climb threshold

`CLIMB_SLOPE_THRESHOLD = 0.0002` per tick, measured over `SLOPE_WINDOW_TICKS = 100`.

Measured by sliding a window across the same ten traces and labelling each window by what happens
after it — "pre-transition" if `global_entropy` crosses 0.7 within the next 300 ticks, "calm"
otherwise.

**The first pass measured the wrong population.** It scored every window below 0.7, but the design
only ever consults the slope below 0.3 — above that the gauge is already amber or red and needs no
forewarning. Re-measured on the band the signal is actually used in (`global_entropy < 0.3`,
n = 278 pre-transition, 13482–14982 calm depending on window):

| window | threshold | caught (recall) | false alarm |
|---|---|---|---|
| 100 | 0.0002/tick | **78.1%** | **14.4%** |
| 100 | 0.0003/tick | 65.5% | 8.6% |
| 250 | 0.0002/tick | 48.2% | 6.6% |
| 250 | 0.0001/tick | 79.1% | 16.8% |
| 400 | 0.0001/tick | 68.7% | 10.3% |

Restricting to the real band **reverses the window choice**: 100 ticks now dominates 250 and 400
across this band (at the same 0.0002 threshold, widening the window to 250 costs 30 points of
recall). It also drops the data requirement to ~150 snapshots instead of 500, which removes the
payload risk that the wider window carried.

**The two distributions overlap badly and the design does not pretend otherwise.** At a 100-tick
window the pre-transition median is 0.000401 against a calm median of 0.000008 — but calm's p95 is
0.000435, above the pre-transition median. No threshold is both sensitive and clean.

`0.0002` picks recall over cleanliness because the two errors do not cost the same: a missed
transition costs the entire value of the signal, while a false alarm costs one amber dot on a gauge
that still displays the real number beside it.

Sample-size caveat, stated rather than smoothed over: only 278 windows are pre-transition in this
band, because the stretch spent below 0.3 shortly before a transition is short. The percentages
carry that uncertainty.

## Architecture

One pure module holds every numeric decision; components only render.

`frontend/src/shared/lib/entropyScale.ts` (new), following the `schemaVersion.ts` precedent:

| Export | Responsibility |
|---|---|
| `SLOPE_WINDOW_TICKS = 100`, `CLIMB_SLOPE_THRESHOLD = 0.0002` | the two measured constants, with the recall/false-alarm table in the doc comment |
| `entropyAxisDomain(values: number[])` | adaptive domain, as specified above |
| `entropySlope(points: {tick, entropy}[], window)` | per-tick slope across the window, `null` when the series spans fewer than `window` ticks — never extrapolated from two points |
| `entropyStatus(value, slope)` | `'calm' \| 'climbing' \| 'elevated' \| 'critical'` |

Keeping these out of the components makes them testable against the measured traces without
rendering, and gives the thresholds exactly one definition instead of the three scattered copies
that exist today.

`entropyStatus` maps: `value >= 0.7` → `critical`; `0.3 <= value < 0.7` → `elevated`;
`value < 0.3` with `slope >= CLIMB_SLOPE_THRESHOLD` → `climbing`; otherwise `calm`. A `null` slope
never produces `climbing` — absence of data is not evidence of calm *or* of climbing, and the value
bands still apply.

The `< 0.3` guard is not incidental: it is the exact population the threshold was calibrated on.
Applying the same threshold above 0.3 would be using a number outside the range where it was
measured.

### Four edits, one job each

1. `features/chronicle/components/MetricsSparkline.tsx` — `domain` from `entropyAxisDomain`.
2. `features/wavefunction/components/EntropyChart.tsx` — stop synthesising three points from
   `delta` (previous, linearly interpolated midpoint, current) and take real `history`; adaptive
   `domain`. `WavefunctionLens` supplies it from `useSnapshots(universeId, { limit: 150 })` — enough
   to cover the 100-tick slope window with margin.
3. `features/wavefunction/components/WavefunctionGauges.tsx` — `entropyTone` delegates to
   `entropyStatus`; `climbing` renders amber with the slope in `meta`; the local threshold logic is
   deleted.
4. `shared/lib/schemaVersion.ts` — the 2→3 boundary description still tells the user entropy "now
   sits at the drift/lambda equilibrium (~0.02–0.37)". That is the same superseded Task 5 figure,
   shown as user-facing text about the very system being viewed. Rewrite it against the measured
   behaviour: low for roughly a thousand ticks, then a transition to the ceiling on most seeds.

`useSnapshots` gains a `limit` parameter, defaulting to the current 50 so existing callers do not
change behaviour.

`features/wavefunction` importing `useSnapshots` from `@/features/simulation` goes through that
feature's `index.ts` public API, which the layering rule allows.

## Testing

TDD, and every test gets a real bite-check — the component is broken on purpose and the test watched
to fail, following the precedent set in P2 Task 10 rather than reasoning that it would fail.

- `shared/lib/__tests__/entropyScale.test.ts` — domain in the low regime, at the ceiling, and on
  empty input; `entropySlope` returning `null` below the window size; `entropyStatus` classifying
  each band, with slopes constructed to sit just above and just below the threshold so the boundary
  itself is pinned.

  For the status cases the tests use **series built to a stated slope**, not seed traces quoted from
  the measurement table. The table's marks are ~500 ticks apart, so a slope read off it is an average
  over five windows and does not tell you what a 100-tick window sees — e.g. seed 1 from tick 500 to
  1000 averages 0.00017/tick, below the threshold, even though that stretch ends in a transition.
  Asserting `climbing` from such a figure would be asserting something not measured. Traces belong in
  the spec as evidence for the threshold; the unit tests pin the function against inputs whose slope
  is known exactly.
- `shared/lib/__tests__/schemaVersion.test.ts` — updated if it asserts the old description string.
- Render tests: the gauge in `climbing` state, and `EntropyChart` with empty `history`.

Matchers stay plain (`.not.toBeNull()` etc.) — the project does not install `jest-dom`, a precedent
recorded since P1's `pressurePanel.test.tsx`.

No PHP and no Rust are touched, so there is no backend test work and **no golden master
rebaseline**.

## Explicitly out of scope

- `AutopoieticEvolutionEngine` (`worldos.autopoiesis.entropy_threshold`, default 0.70). The initial
  survey suspected this gate had gone dead under the new semantics; the measurement says otherwise —
  8/10 seeds exceed 0.7, so it still fires. Worth noting separately: `config/worldos.php` declares no
  `autopoiesis` key at all, so both call sites always fall back to the hardcoded 0.70 default and no
  configuration can change it. That is a real defect, but a different one.
- `collapseTone` — `collapse_probability` is derived from entropy (`WavefunctionProjector.php:22`),
  so it recovers on its own once entropy is understood correctly.
- **`global_entropy` is a phase behind its own zones.** `systems/mod.rs` runs `global_update`
  (which averages zone entropy into `global_entropy`) at step 2, then `diffusion` (step 3) and
  `post_process` (step 4) modify zone entropy again. So each snapshot's `global_entropy` describes
  the zones as they were mid-tick. Found while checking an impossible reading in the probe (seed 5
  at tick 3000: `zone_min = 0.960` above `global = 0.940`). The frontend currently plots only
  `global_entropy`, so nothing contradicts itself yet — but any view showing both will. Fixing it
  changes dynamics and forces a golden master rebaseline, so it is recorded as separate debt.

## Known risks

- An adaptive axis makes two viewings non-comparable. Mitigated by labelling the current range on
  every frame, not by reverting to a fixed axis.
- The climb signal catches 78% of transitions and false-alarms 14% of the time, on 278 measured
  pre-transition windows. Rendered as an advisory amber beside the real number, not as an alarm, and
  never described in the UI as a prediction.
- Every measurement here comes from one fixture (ring of 8 zones, no Ruler unless stated).
  Production universes are built by `MacroAgentSpawnService` under pressure-dependent rules that
  this probe does not reproduce. The thresholds are calibrated to the fixture, and should be
  re-checked against a real universe's snapshot history once one has run far enough.
