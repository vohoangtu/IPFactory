# Entropy equilibrium grid — P2 measurement gate (Task 4)

## Purpose

Before wiring the new entropy-sink functional form into the kernel, measure whether the
**coupled** system `(H, x)` actually has a connected interior fixed point over a grid of
`lambda_base × kappa`, instead of assuming the single-variable algebra (which only bounds `H`
for a *given* `x`) generalizes once `x`'s own dynamics (which depend back on `H` via
`structured -= entropy * 0.02 * structured`, `local_update.rs:56`) are included.

P1 tried a different form, `k·x·H`, and measured exactly two coefficients (`k=0.03` pinned at
0.9985, `k=0.15` collapsed to the 0.008 floor), then concluded there was no usable window. That
conclusion was correct for that functional form and those two points, but two points are not a
map. This task sweeps a full grid for the *new* form — `lambda(x) = lambda_base * (1 + kappa *
order(x))`, with `order(x) = clamp(x / BASE, 0, 1)` bounding the sink rate exactly rather than
approximately — before any kernel code changes.

## Fix round 1 (this revision)

A review of the first version of this gate found a **Critical** fidelity gap plus two Important
gaps. The project owner ruled on the remedy; all three are addressed below and the whole grid was
re-measured with the corrected probe. **The centre point and window bounds in this document
supersede the first version's — do not use the earlier `(0.0095, 2.5)` centre.**

### Finding 1 (Critical) — the probe omitted a real entropy source

`local_update.rs:52` does `z.state.entropy += k1 * delta_structured` every tick, **before** the
drift line — a second unconditional entropy source the first version of `settle()` did not
model. `k1 = zp.entropy_coefficient * K1_ENTROPY_PER_STRUCTURED`, where
`K1_ENTROPY_PER_STRUCTURED = 0.01` (`constants.rs:5`) and `entropy_coefficient` varies per zone
via `zone_params.rs` (`PARAM_SPREAD = 0.5`, so a real zone's multiplier lands in `[0.5x, 1.5x]`
of the genome value). This document models `k1` at the genome's **default** `entropy_coefficient
= 1.0` — the un-scaled midpoint of that spread, not either extreme — giving `k1 = 1.0 * 0.01 =
0.01`. `settle()` now adds `k1 * delta_structured` to `H` at the same point in the sequence the
kernel does: right after the organization step, before drift/sink:

```
entropy_after_organisation = H + k1 * delta_structured
H' = entropy_after_organisation * (1 - lambda(x)) + DRIFT, clamped to [0, 1]
x' = x + delta_structured - H_old * 0.02 * x_old, floored at 0     (unchanged, already matched
                                                                      local_update.rs:50-57)
```

This omission mattered most at the low-`lambda_base` edge, exactly as flagged: in the first
version, `lambda_base = 0.004, kappa = 0` measured `H* = 0.75` (comfortably interior). With the
k1 term included, the **same** coefficients now measure `H* = 0.999` — ceiling-pinned. The
omitted source was not a rounding artefact; it silently hid the true location of the low-`lambda`
edge, which is precisely the edge the downstream tasks were told to seed their bounds from.

### Finding 2 (Important) — the grid never located the true edges

The first version's 132-cell grid returned 132/132 interior — it never swept far enough in either
direction to find a degenerate cell, so the "window" reported was just the swept range, and the
"centre" was its midpoint, not the midpoint of anything real.

The grid is now **widened until degenerate cells appear on both sides**:
`lambda_base` swept from `0.001` to `0.031` (both below and well above the old range), `kappa`
swept from `0` to `20` (well above the old max of `5.0`). The widened 16×11 = 176-cell grid
produces **15 ceiling-pinned cells** (`H* > 0.95`, low `lambda_base`) and **74 floor-pinned
cells** (`H* < 0.02`, high `lambda_base` combined with high `kappa`) — both degenerate modes are
now directly observed, not inferred.

The old `interior * 4 >= total` ratio assertion stopped meaning anything once the grid
deliberately sweeps into degenerate territory on purpose — a wider degenerate margin would
silently shrink that ratio without saying anything about whether the interior region is still
*one* window or has fragmented into disconnected islands. It is replaced with a real connectivity
check: a 4-connected flood-fill from the interior region's own centroid, asserting that **every**
interior cell in the grid is reachable from that seed. A fragmented interior would fail this even
if the raw cell count still happened to clear the old ratio. See
`test_there_is_a_connected_interior_window_in_the_lambda_kappa_grid` in
`engine/worldos-core/tests/entropy_equilibrium_grid.rs`.

### Finding 3 (Important) — the separation test measured a theoretical maximum, not the real one

`settle_fixed_order` pins `order` to literal `0.0`/`1.0`, bypassing `x`'s own dynamics. At
`(lambda_base=0.008, kappa=3.0)` the fully-coupled system actually settles at `order ≈ 0.222`
(from the original grid's row for these coefficients) — nowhere near either endpoint, so the
fixed-order test's 0.28 gap was not a measurement of what a real zone pair reaches.

A second measurement was added: two zones sharing the same genome `lambda_base` but differing
only by the per-zone spread `zone_params.rs` applies today to `entropy_coefficient` (and a future
kernel change would apply the same way to `entropy_sink_rate`) — `PARAM_SPREAD = 0.5`, so
multipliers span `[0.5x, 1.5x]`. Both zones run the **full** coupled `settle()` (not
`settle_fixed_order`), so `x` reaches whatever order the dynamics actually give it. Both numbers
are now printed side by side, labelled.

**Fix round 2 correction — the two numbers are not comparable, and neither is a "bound" on the
other.** The first revision of this document called the fixed-order number a "theoretical bound"
on the real-zone number. That label is wrong and is corrected here. The two measurements hold
different variables fixed:

- **order-only separation** (`lambda_base` fixed at `0.008`, `order` forced to `0.0`/`1.0`):
  isolates the kappa/order effect alone, with `lambda_base` never varying.
- **realised zone separation** (`lambda_base` spread `0.5x`/`1.5x`, `order` free to settle from
  the full coupled dynamics): lets **both** `lambda_base` and `order` vary together, the way a
  real zone pair would.

Because the two measurements fix different things, **order-only separation is not an upper bound
on realised zone separation** — it answers a narrower question (how much can `kappa`/`order`
alone separate two zones at one fixed `lambda_base`), while the realised number answers a
different, broader question (how much do two zones actually separate once `lambda_base` also
varies by the real per-zone spread). The realised gap coming out larger (0.667 vs. 0.281,
labelled below) is **not a contradiction** — the two numbers were never measuring the same thing.
Beyond that basic reason, there is also a mechanism worth noting for why the realised gap is as
large as it is: a reinforcing feedback the order-only test cannot see, because it holds `order`
constant instead of letting it respond to `H`. The weaker zone's higher `H*` suppresses `x`
growth (`local_update.rs:56` decay term), which keeps `order` — and thus `lambda` — low, which
keeps `H*` high; the stronger zone's lower `H*` runs the same loop in reverse. This mechanism is
secondary to the variable-holding explanation above, not a replacement for it.

### Minor (noted, not modelled)

The probe clamps `H` to `[0, 1]`; the real kernel also floors at `entropy.max(DRIFT)`
(`local_update.rs:61`). Immaterial here since `DRIFT = 0.003` is below the `0.02` interior floor
used by `is_interior`, and Task 5 removes that floor anyway. Recorded, not modelled.

## Command run

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --test entropy_equilibrium_grid -- --test-threads=1 --nocapture 2>&1'
```

(`--test-threads=1` used only to keep the three tests' `--nocapture` output from interleaving in
this document; it does not change what is measured.)

## Full grid output (verbatim `--nocapture`; grid numbers from fix round 1, separation-test print
labels updated in fix round 2 — same numbers, corrected labels only, re-verified by rerunning
just that test)

```
running 3 tests
test test_order_coupling_separates_organised_from_ragged ... [order-only separation, lambda_base CỐ ĐỊNH=0.008, order ép cứng 0/1] ragged H* = 0.375000, organised H* = 0.093750, gap = 0.281250
[realised zone separation, lambda_base spread 0.5x/1.5x, order TỰ DO] zone-yếu H* = 0.848823 (order=0.0589), zone-mạnh H* = 0.181506 (order=0.2755), gap = 0.667317
GHI CHÚ: order-only separation (0.281250) và realised zone separation (0.667317) giữ cố định các biến KHÁC NHAU (lambda_base cố định vs. lambda_base+order cùng tự do) nên KHÔNG so sánh trực tiếp được — số thứ hai lớn hơn số thứ nhất KHÔNG phải nghịch lý, chỉ là hai câu hỏi khác nhau.
ok
test test_sink_rate_must_exceed_drift ... ok
test test_there_is_a_connected_interior_window_in_the_lambda_kappa_grid ... lambda_base  kappa    H*        x*      interior
    0.0010    0.00   1.00000    5.000 false
    0.0010    2.00   1.00000    5.000 false
    0.0010    4.00   1.00000    5.000 false
    0.0010    6.00   1.00000    5.000 false
    0.0010    8.00   1.00000    5.000 false
    0.0010   10.00   1.00000    5.000 false
    0.0010   12.00   1.00000    5.000 false
    0.0010   14.00   1.00000    5.000 false
    0.0010   16.00   1.00000    5.000 false
    0.0010   18.00   1.00000    5.000 false
    0.0010   20.00   1.00000    5.000 false
    0.0030    0.00   1.00000    5.000 false
    0.0030    2.00   1.00000    5.000 false
    0.0030    4.00   1.00000    5.000 false
    0.0030    6.00   1.00000    5.000 false
    0.0030    8.00   0.93190    5.365 true
    0.0030   10.00   0.83173    6.012 true
    0.0030   12.00   0.73151    6.835 true
    0.0030   14.00   0.63121    7.921 true
    0.0030   16.00   0.53077    9.420 true
    0.0030   18.00   0.42997   11.630 true
    0.0030   20.00   0.32780   15.267 true
    0.0050    0.00   0.79900    6.258 true
    0.0050    2.00   0.69886    7.155 true
    0.0050    4.00   0.59867    8.352 true
    0.0050    6.00   0.49840   10.032 true
    0.0050    8.00   0.39799   12.563 true
    0.0050   10.00   0.29727   16.821 true
    0.0050   12.00   0.19535   25.616 true
    0.0050   14.00   0.10330   47.683 true
    0.0050   16.00   0.05364   85.373 true
    0.0050   18.00   0.03931   99.220 true
    0.0050   20.00   0.03467   99.311 true
    0.0070    0.00   0.57043    8.765 true
    0.0070    2.00   0.47022   10.633 true
    0.0070    4.00   0.36989   13.518 true
    0.0070    6.00   0.26931   18.566 true
    0.0070    8.00   0.16799   29.767 true
    0.0070   10.00   0.07932   61.204 true
    0.0070   12.00   0.04151   99.177 true
    0.0070   14.00   0.03467   99.311 true
    0.0070   16.00   0.02976   99.408 true
    0.0070   18.00   0.02607   99.481 true
    0.0070   20.00   0.02319   99.538 true
    0.0090    0.00   0.44344   11.275 true
    0.0090    2.00   0.34315   14.571 true
    0.0090    4.00   0.24262   20.608 true
    0.0090    6.00   0.14150   35.317 true
    0.0090    8.00   0.05936   79.626 true
    0.0090   10.00   0.03730   99.260 true
    0.0090   12.00   0.03037   99.396 true
    0.0090   14.00   0.02561   99.490 true
    0.0090   16.00   0.02214   99.559 true
    0.0090   18.00   0.01950   99.612 false
    0.0090   20.00   0.01742   99.653 false
    0.0110    0.00   0.36264   13.788 true
    0.0110    2.00   0.26226   19.065 true
    0.0110    4.00   0.16140   30.979 true
    0.0110    6.00   0.06834   70.793 true
    0.0110    8.00   0.03729   99.260 true
    0.0110   10.00   0.02916   99.420 true
    0.0110   12.00   0.02394   99.523 true
    0.0110   14.00   0.02031   99.596 true
    0.0110   16.00   0.01763   99.649 false
    0.0110   18.00   0.01558   99.689 false
    0.0110   20.00   0.01395   99.722 false
    0.0130    0.00   0.30669   16.303 true
    0.0130    2.00   0.20621   24.247 true
    0.0130    4.00   0.10543   47.283 true
    0.0130    6.00   0.04149   99.177 true
    0.0130    8.00   0.03036   99.396 true
    0.0130   10.00   0.02394   99.523 true
    0.0130   12.00   0.01976   99.606 false
    0.0130   14.00   0.01682   99.665 false
    0.0130   16.00   0.01465   99.708 false
    0.0130   18.00   0.01297   99.741 false
    0.0130   20.00   0.01163   99.768 false
    0.0150    0.00   0.26567   18.821 true
    0.0150    2.00   0.16506   30.292 true
    0.0150    4.00   0.06779   71.951 true
    0.0150    6.00   0.03465   99.312 true
    0.0150    8.00   0.02561   99.491 true
    0.0150   10.00   0.02030   99.596 true
    0.0150   12.00   0.01682   99.665 false
    0.0150   14.00   0.01436   99.714 false
    0.0150   16.00   0.01252   99.750 false
    0.0150   18.00   0.01111   99.778 false
    0.0150   20.00   0.00998   99.801 false
    0.0170    0.00   0.23429   21.341 true
    0.0170    2.00   0.13355   37.436 true
    0.0170    4.00   0.04529   99.102 true
    0.0170    6.00   0.02974   99.409 true
    0.0170    8.00   0.02214   99.559 true
    0.0170   10.00   0.01763   99.649 false
    0.0170   12.00   0.01464   99.708 false
    0.0170   14.00   0.01252   99.750 false
    0.0170   16.00   0.01094   99.782 false
    0.0170   18.00   0.00971   99.806 false
    0.0170   20.00   0.00873   99.826 false
    0.0190    0.00   0.20953   23.863 true
    0.0190    2.00   0.10867   45.984 true
    0.0190    4.00   0.03925   99.221 true
    0.0190    6.00   0.02605   99.482 true
    0.0190    8.00   0.01950   99.612 false
    0.0190   10.00   0.01557   99.689 false
    0.0190   12.00   0.01297   99.741 false
    0.0190   14.00   0.01111   99.778 false
    0.0190   16.00   0.00971   99.806 false
    0.0190   18.00   0.00863   99.828 false
    0.0190   20.00   0.00776   99.845 false
    0.0210    0.00   0.18948   26.389 true
    0.0210    2.00   0.08865   56.240 true
    0.0210    4.00   0.03463   99.312 true
    0.0210    6.00   0.02318   99.539 true
    0.0210    8.00   0.01742   99.653 false
    0.0210   10.00   0.01395   99.722 false
    0.0210   12.00   0.01163   99.768 false
    0.0210   14.00   0.00998   99.801 false
    0.0210   16.00   0.00873   99.826 false
    0.0210   18.00   0.00776   99.845 false
    0.0210   20.00   0.00699   99.860 false
    0.0230    0.00   0.17291   28.916 true
    0.0230    2.00   0.07248   68.362 true
    0.0230    4.00   0.03098   99.384 true
    0.0230    6.00   0.02088   99.584 true
    0.0230    8.00   0.01574   99.686 false
    0.0230   10.00   0.01263   99.748 false
    0.0230   12.00   0.01055   99.789 false
    0.0230   14.00   0.00905   99.819 false
    0.0230   16.00   0.00793   99.842 false
    0.0230   18.00   0.00706   99.859 false
    0.0230   20.00   0.00635   99.873 false
    0.0250    0.00   0.15900   31.447 true
    0.0250    2.00   0.05951   82.232 true
    0.0250    4.00   0.02803   99.443 true
    0.0250    6.00   0.01899   99.622 false
    0.0250    8.00   0.01436   99.714 false
    0.0250   10.00   0.01154   99.770 false
    0.0250   12.00   0.00965   99.807 false
    0.0250   14.00   0.00829   99.834 false
    0.0250   16.00   0.00727   99.855 false
    0.0250   18.00   0.00647   99.871 false
    0.0250   20.00   0.00583   99.884 false
    0.0270    0.00   0.14715   33.979 true
    0.0270    2.00   0.04925   97.460 true
    0.0270    4.00   0.02559   99.491 true
    0.0270    6.00   0.01742   99.653 false
    0.0270    8.00   0.01320   99.737 false
    0.0270   10.00   0.01062   99.788 false
    0.0270   12.00   0.00889   99.823 false
    0.0270   14.00   0.00764   99.847 false
    0.0270   16.00   0.00670   99.866 false
    0.0270   18.00   0.00597   99.881 false
    0.0270   20.00   0.00538   99.893 false
    0.0290    0.00   0.13693   36.515 true
    0.0290    2.00   0.04387   99.130 true
    0.0290    4.00   0.02354   99.531 true
    0.0290    6.00   0.01608   99.679 false
    0.0290    8.00   0.01221   99.756 false
    0.0290   10.00   0.00984   99.804 false
    0.0290   12.00   0.00824   99.835 false
    0.0290   14.00   0.00709   99.858 false
    0.0290   16.00   0.00622   99.876 false
    0.0290   18.00   0.00554   99.889 false
    0.0290   20.00   0.00500   99.900 false
    0.0310    0.00   0.12803   39.053 true
    0.0310    2.00   0.04027   99.201 true
    0.0310    4.00   0.02180   99.566 true
    0.0310    6.00   0.01494   99.702 false
    0.0310    8.00   0.01136   99.773 false
    0.0310   10.00   0.00917   99.817 false
    0.0310   12.00   0.00768   99.847 false
    0.0310   14.00   0.00661   99.868 false
    0.0310   16.00   0.00580   99.884 false
    0.0310   18.00   0.00517   99.897 false
    0.0310   20.00   0.00466   99.907 false

nội: 87/176 ô (dính trần: 15, dính sàn: 74)

trọng tâm vùng nội (true centre): lambda_base ≈ 0.01337, kappa ≈ 6.736
ô lưới gần trọng tâm nhất: lambda_base = 0.0130, kappa = 6.00
thành phần liên thông từ trọng tâm: 87/87 ô nội reachable
ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

## Interior window found — true edges, not swept-range midpoints

**87/176 cells (49%) are interior**, with **15 ceiling-pinned** and **74 floor-pinned** cells
directly observed — both degenerate modes located, not inferred:

- **Ceiling edge** (`H* > 0.95`): at `kappa = 0`, ceiling-pinned up to `lambda_base = 0.003`
  (`H* = 1.0`), clears to interior by `lambda_base = 0.005` (`H* = 0.799`). Higher `kappa` pushes
  this edge to *smaller* `lambda_base` (e.g. at `kappa = 8`, `lambda_base = 0.003` is already
  interior at `H* = 0.932`) — more order-coupling makes the sink more effective sooner, so it
  narrows the ceiling-degenerate region rather than widening it.
- **Floor edge** (`H* < 0.02`): monotonically reached by increasing `lambda_base` **and/or**
  `kappa` together — e.g. at `lambda_base = 0.009`, floor-pinned only appears at `kappa ≥ 18`; at
  `lambda_base = 0.025`, floor-pinned already appears at `kappa ≥ 6`. The window narrows as both
  parameters grow, so the true high-`lambda_base` edge at `kappa = 0` was **not** reached within
  this sweep (still interior at `lambda_base = 0.031`, `H* = 0.128`) — the floor is driven mainly
  by `kappa`, not `lambda_base` alone, at low `kappa`.
- The interior region is **not a rectangle** — it is a shrinking wedge: wide in `kappa` at low
  `lambda_base`, narrow in `kappa` at high `lambda_base`.

**Connectivity (finding 2's replacement for the old ratio assertion):** flood-fill from the
region's own centroid reaches **87/87** interior cells — the window is a single connected region,
not fragmented islands, confirmed by measurement rather than assumed from a monotonic-looking
table.

**True centre (finding 2):** the centroid of all 87 interior cells is
**`lambda_base ≈ 0.01337`, `kappa ≈ 6.736`** — the nearest sampled grid point,
**`lambda_base = 0.013`, `kappa = 6.0`** (`H* = 0.04149`, interior, with interior neighbours on
all four sides in the swept grid), is what downstream tasks should treat as the recommended
default. **This supersedes the earlier `(0.0095, 2.5)` centre reported before fix round 1** — that
number was the midpoint of an *unedged* sweep, not the centre of the actual window; the naive
midpoint of this wider sweep's raw axis extents (`lambda_base ≈ 0.016, kappa ≈ 10`) is in fact
**not** interior (`lambda_base = 0.017, kappa = 10` measures `H* = 0.01763`, floor-pinned) —
concrete proof that axis-extent midpoints are not a safe way to pick an operating point once the
window is not rectangular.

## Organised vs. ragged separation — two different, non-comparable quantities

`test_order_coupling_separates_organised_from_ragged` fixes `lambda_base = 0.008`, `kappa = 3.0`
as its starting coefficients and measures **two distinct quantities that hold different
variables fixed**. Neither is a bound on the other — see the fix-round-2 correction below the
numbers.

**Order-only separation** (`lambda_base` held fixed at `0.008`; `order` forced to literal
`0.0`/`1.0`, bypassing `x`'s own dynamics — isolates the `kappa`/`order` effect alone, with
`lambda_base` never varying):

```
ragged H*    = 0.375000
organised H* = 0.093750
gap          = 0.281250
```

**Realised zone separation** (finding 3 — two zones sharing the same genome `lambda_base` but
differing by the `[0.5x, 1.5x]` per-zone spread `zone_params.rs` applies via `PARAM_SPREAD`; both
`lambda_base` **and** `order` are free — each zone runs the full `settle()` so `x`/`order` follow
their own dynamics):

```
weak zone (0.5x lambda_base = 0.004):   H* = 0.848823, order = 0.0589
strong zone (1.5x lambda_base = 0.012): H* = 0.181506, order = 0.2755
gap                                   = 0.667317
```

**Correction (fix round 2): these two numbers are not comparable, and the realised gap being
larger is not a contradiction.** The first revision of this document labelled the order-only
number a "theoretical bound" on the realised number. That is wrong. The two measurements fix
different variables — order-only holds `lambda_base` fixed and forces `order`; realised holds
neither fixed, letting both `lambda_base` (via the real per-zone spread) and `order` (via the
real dynamics) vary together. Because they answer different questions — "how much can
`kappa`/`order` alone separate two zones at one `lambda_base`" versus "how much do two zones
actually separate once `lambda_base` also varies by its real spread" — the realised gap (0.667)
exceeding the order-only gap (0.281) says nothing contradictory; it is simply a bigger number for
a bigger question. Beyond that basic reason, there is also a mechanism worth noting for *why* the
realised gap is as large as it is: a reinforcing feedback the order-only measurement cannot see,
because it holds `order` constant instead of letting it respond to `H`. The weak zone's higher
`H*` suppresses `x` growth via the decay term
(`structured -= entropy * 0.02 * structured`, `local_update.rs:56`), which keeps `order` — and
therefore `lambda = lambda_base*(1+kappa*order)` — low, which keeps `H*` high. The strong zone's
lower `H*` runs the same loop in reverse. This mechanism is secondary to the variable-holding
explanation above, not a replacement for it. Required threshold was `> 0.05` on the order-only
number only (the realised number is reported for information, no threshold applied to it per the
owner's instruction); both numbers clear `0.05` regardless.

## Conclusion: proceed

The coupled `(H, x)` system has a genuinely connected interior fixed point — now confirmed by
flood-fill connectivity, not just a ratio of cells — over a real window bounded by directly
observed ceiling- and floor-pinned cells on both sides. The order-coupling term produces a large
separation between well-organised and ragged zones under both the order-only measurement
(`lambda_base` fixed, `0.281`) and the realised zone-spread measurement (`lambda_base` and
`order` both free, `0.667`) — two different, non-comparable quantities (fix round 2), not a
"real" number exceeding a "bound." No failure mode was found for this functional form within the
swept range; the fix-round-1 review changed the *numbers* (centre moved from `(0.0095, 2.5)` to
`(0.013, 6.0)`; the window shape is now known to be a wedge, not a rectangle) and fix round 2
corrected the *labelling* of the two separation numbers, but neither round changed the overall
verdict.

**Task 5** should use `entropy_sink_rate = 0.013`, `entropy_order_coupling = 6.0` as the default
genome centre (not the superseded `0.0095`/`2.5`).

**Task 8** should seed/narrow its calibration search using: `lambda_base` interior existence
range `[0.003, 0.031]` (ceiling edge located at the low end; high end not fully bounded at
`kappa = 0` within this sweep), `kappa` interior existence range `[0, 20]` (floor edge located,
narrowing the viable `lambda_base` range as `kappa` grows), and should be aware the window is a
shrinking wedge, not a rectangle — a bound that is safe at low `kappa` may not be safe at high
`kappa`, and vice versa.

## Workspace regression check

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
```

All suites `ok`, **149 passed / 0 failed / 3 ignored** total (146 pre-existing + 3 tests in this
file; the 3 ignored are the pre-existing deliberate quarantines, untouched). The `golden_master`
suite (`test_golden_master_is_self_consistent`, `test_golden_master_hash_is_pinned`) is
unchanged — expected, since this task adds/edits a test file only and touches no kernel code.
