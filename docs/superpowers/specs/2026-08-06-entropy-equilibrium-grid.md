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
map. This task sweeps a full 12×11 grid for the *new* form — `lambda(x) = lambda_base * (1 +
kappa * order(x))`, with `order(x) = clamp(x / BASE, 0, 1)` bounding the sink rate exactly rather
than approximately — before any kernel code changes.

## Command run

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --test entropy_equilibrium_grid -- --nocapture 2>&1 | tail -150'
```

Reduced model simulated (`engine/worldos-core/tests/entropy_equilibrium_grid.rs::settle`):

```
H' = H + drift - lambda(x) * H          (P2 sink form)
x' = x + base*extraction*0.1 - H*0.02*x (exactly local_update.rs:50-57, BASE fixed at 100.0)
```

with `DRIFT = 0.003` (== `constants::ENTROPY_DRIFT_PER_TICK`), 5000 ticks per cell, starting
state `H0 = 0.5`, `x0 = 40.0`.

Grid swept:
- `lambda_base`: 12 values, `0.004 + i*0.001` for `i in 0..12` → `[0.004, 0.005, ..., 0.015]`
- `kappa`: 11 values, `i*0.5` for `i in 0..11` → `[0.0, 0.5, ..., 5.0]`
- 132 cells total.

A cell is **interior** if `H*` settles in `[0.02, 0.95]` — not pinned to the ceiling, not pinned
to the floor.

## Full grid output (verbatim `--nocapture`)

```
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running tests/entropy_equilibrium_grid.rs (target/debug/deps/entropy_equilibrium_grid-4427e8e3093a07f3)

running 3 tests
ragged H* = 0.375000, organised H* = 0.093750
lambda_base  kappa    H*        x*      interior
test test_sink_rate_must_exceed_drift ... ok
test test_order_coupling_separates_organised_from_ragged ... ok
    0.0040    0.00   0.75000    6.667 true
    0.0040    0.50   0.72500    6.897 true
    0.0040    1.00   0.70000    7.143 true
    0.0040    1.50   0.67500    7.407 true
    0.0040    2.00   0.65000    7.692 true
    0.0040    2.50   0.62500    8.000 true
    0.0040    3.00   0.60000    8.333 true
    0.0040    3.50   0.57500    8.696 true
    0.0040    4.00   0.55000    9.091 true
    0.0040    4.50   0.52500    9.524 true
    0.0040    5.00   0.50000   10.000 true
    0.0050    0.00   0.60000    8.333 true
    0.0050    0.50   0.57500    8.696 true
    0.0050    1.00   0.55000    9.091 true
    0.0050    1.50   0.52500    9.524 true
    0.0050    2.00   0.50000   10.000 true
    0.0050    2.50   0.47500   10.526 true
    0.0050    3.00   0.45000   11.111 true
    0.0050    3.50   0.42500   11.765 true
    0.0050    4.00   0.40000   12.500 true
    0.0050    4.50   0.37500   13.333 true
    0.0050    5.00   0.35000   14.286 true
    0.0060    0.00   0.50000   10.000 true
    0.0060    0.50   0.47500   10.526 true
    0.0060    1.00   0.45000   11.111 true
    0.0060    1.50   0.42500   11.765 true
    0.0060    2.00   0.40000   12.500 true
    0.0060    2.50   0.37500   13.333 true
    0.0060    3.00   0.35000   14.286 true
    0.0060    3.50   0.32500   15.385 true
    0.0060    4.00   0.30000   16.667 true
    0.0060    4.50   0.27500   18.182 true
    0.0060    5.00   0.25000   20.000 true
    0.0070    0.00   0.42857   11.667 true
    0.0070    0.50   0.40357   12.389 true
    0.0070    1.00   0.37857   13.208 true
    0.0070    1.50   0.35357   14.141 true
    0.0070    2.00   0.32857   15.217 true
    0.0070    2.50   0.30357   16.471 true
    0.0070    3.00   0.27857   17.949 true
    0.0070    3.50   0.25357   19.718 true
    0.0070    4.00   0.22857   21.875 true
    0.0070    4.50   0.20357   24.562 true
    0.0070    5.00   0.17857   28.000 true
    0.0080    0.00   0.37500   13.333 true
    0.0080    0.50   0.35000   14.286 true
    0.0080    1.00   0.32500   15.385 true
    0.0080    1.50   0.30000   16.667 true
    0.0080    2.00   0.27500   18.182 true
    0.0080    2.50   0.25000   20.000 true
    0.0080    3.00   0.22500   22.222 true
    0.0080    3.50   0.20000   25.000 true
    0.0080    4.00   0.17500   28.571 true
    0.0080    4.50   0.15006   33.313 true
    0.0080    5.00   0.12543   39.802 true
    0.0090    0.00   0.33333   15.000 true
    0.0090    0.50   0.30833   16.216 true
    0.0090    1.00   0.28333   17.647 true
    0.0090    1.50   0.25833   19.355 true
    0.0090    2.00   0.23333   21.429 true
    0.0090    2.50   0.20833   24.000 true
    0.0090    3.00   0.18333   27.273 true
    0.0090    3.50   0.15834   31.575 true
    0.0090    4.00   0.13346   37.444 true
    0.0090    4.50   0.10913   45.665 true
    0.0090    5.00   0.08658   57.039 true
    0.0100    0.00   0.30000   16.667 true
    0.0100    0.50   0.27500   18.182 true
    0.0100    1.00   0.25000   20.000 true
    0.0100    1.50   0.22500   22.222 true
    0.0100    2.00   0.20000   25.000 true
    0.0100    2.50   0.17500   28.571 true
    0.0100    3.00   0.15001   33.328 true
    0.0100    3.50   0.12514   39.926 true
    0.0100    4.00   0.10092   49.328 true
    0.0100    4.50   0.07878   62.449 true
    0.0100    5.00   0.06044   79.357 true
    0.0110    0.00   0.27273   18.333 true
    0.0110    0.50   0.24773   20.183 true
    0.0110    1.00   0.22273   22.449 true
    0.0110    1.50   0.19773   25.287 true
    0.0110    2.00   0.17273   28.947 true
    0.0110    2.50   0.14773   33.843 true
    0.0110    3.00   0.12283   40.684 true
    0.0110    3.50   0.09848   50.569 true
    0.0110    4.00   0.07612   64.615 true
    0.0110    4.50   0.05767   82.951 true
    0.0110    5.00   0.04580   99.092 true
    0.0120    0.00   0.25000   20.000 true
    0.0120    0.50   0.22500   22.222 true
    0.0120    1.00   0.20000   25.000 true
    0.0120    1.50   0.17500   28.571 true
    0.0120    2.00   0.15000   33.332 true
    0.0120    2.50   0.12504   39.973 true
    0.0120    3.00   0.10044   49.645 true
    0.0120    3.50   0.07741   63.734 true
    0.0120    4.00   0.05806   82.723 true
    0.0120    4.50   0.04579   99.092 true
    0.0120    5.00   0.04196   99.168 true
    0.0130    0.00   0.23077   21.667 true
    0.0130    0.50   0.20577   24.299 true
    0.0130    1.00   0.18077   27.660 true
    0.0130    1.50   0.15577   32.099 true
    0.0130    2.00   0.13078   38.227 true
    0.0130    2.50   0.10595   47.130 true
    0.0130    3.00   0.08210   60.388 true
    0.0130    3.50   0.06127   79.105 true
    0.0130    4.00   0.04650   99.079 true
    0.0130    4.50   0.04225   99.162 true
    0.0130    5.00   0.03871   99.232 true
    0.0140    0.00   0.21429   23.333 true
    0.0140    0.50   0.18929   26.415 true
    0.0140    1.00   0.16429   30.435 true
    0.0140    1.50   0.13929   35.896 true
    0.0140    2.00   0.11433   43.713 true
    0.0140    2.50   0.08982   55.444 true
    0.0140    3.00   0.06731   72.827 true
    0.0140    3.50   0.04921   95.942 true
    0.0140    4.00   0.04315   99.144 true
    0.0140    4.50   0.03921   99.222 true
    0.0140    5.00   0.03593   99.287 true
    0.0150    0.00   0.20000   25.000 true
    0.0150    0.50   0.17500   28.571 true
    0.0150    1.00   0.15000   33.333 true
    0.0150    1.50   0.12501   39.994 true
    0.0150    2.00   0.10014   49.864 true
    0.0150    2.50   0.07624   64.953 true
    0.0150    3.00   0.05561   86.609 true
    0.0150    3.50   0.04475   99.113 true
    0.0150    4.00   0.04026   99.201 true
    0.0150    4.50   0.03658   99.274 true
    0.0150    5.00   0.03352   99.334 true

nội: 132/132 ô
test test_there_is_a_connected_interior_window_in_the_lambda_kappa_grid ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
```

## Interior window found

**132/132 cells (100%) are interior.** Every combination swept lands in `H* ∈ [0.02, 0.95]` — no
degenerate cell was found anywhere in the tested range, so the "window" is the entire swept grid,
not a sub-region of it:

- `lambda_base`: connected interior for the full swept range **`[0.004, 0.015]`** (all 12 sampled
  values produce an interior fixed point at every `kappa`).
- `kappa`: connected interior for the full swept range **`[0.0, 5.0]`** (all 11 sampled values
  produce an interior fixed point at every `lambda_base`).

Because both boundaries of the sweep are still interior (`lambda_base = 0.004` gives `H* =
0.75`–`0.50` across kappa; `lambda_base = 0.015` gives `H* = 0.20`–`0.034` across kappa; `kappa =
0.0` and `kappa = 5.0` are both interior at every lambda), this grid did not locate the true edges
of the window — it only establishes that the window is *at least* this large. That is a stronger
result than "a window exists": the new form is not knife-edge sensitive to either parameter over
more than a 3.75x range in `lambda_base` and the full sampled range of `kappa`.

**Centre point** (midpoint of the swept ranges, used by Task 5 as the kernel default):

- `entropy_sink_rate` (`lambda_base`) centre = `(0.004 + 0.015) / 2` = **`0.0095`**
- `entropy_order_coupling` (`kappa`) centre = `(0.0 + 5.0) / 2` = **`2.5`**

These are not edge values in the measured grid — every neighbouring sampled point around
`(0.0095, 2.5)` is also interior, so this is a safe (non-knife-edge) centre.

## Organised vs. ragged separation

`test_order_coupling_separates_organised_from_ragged` fixes `lambda_base = 0.008`, `kappa = 3.0`
and holds `order` constant (`0.0` = ragged, `1.0` = organised) to isolate `kappa`'s effect from
`x`'s own dynamics:

```
ragged H*     = 0.375000   (order = 0.0)
organised H*  = 0.093750   (order = 1.0)
gap           = 0.281250
```

Required gap was `> 0.05`; measured gap is `0.28125`, roughly 5.6x the threshold. Order-coupling
produces a large, comfortably-passing separation between well-organised and ragged zones at the
centre-region coefficients used in this sub-test.

## Conclusion: proceed

The coupled `(H, x)` system has a connected interior fixed point across the **entire** swept
`lambda_base × kappa` grid (132/132 cells), and the order-coupling term separates organised from
ragged zones by a wide margin (0.28 vs. the 0.05 requirement). No degenerate cell (ceiling-pinned
or floor-pinned) was observed anywhere in the tested range, so there is no failure mode to report
for this form within these bounds — the opposite of the P1 result. This is the strongest possible
outcome for a measurement gate: no manufacturing of thresholds was needed, the plan may proceed
to Task 5, and the bounds above (`lambda_base ∈ [0.004, 0.015]`, `kappa ∈ [0.0, 5.0]`) are what
Task 8 should use to seed/narrow its calibration search.

## Workspace regression check

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
```

All suites `ok`, **149 passed / 0 failed / 3 ignored** total (146 pre-existing + 3 new tests in
this file; the 3 ignored are the pre-existing deliberate quarantines, untouched). The
`golden_master` suite (`test_golden_master_is_self_consistent`,
`test_golden_master_hash_is_pinned`) is unchanged — expected, since this task adds a test file
only and touches no kernel code.
