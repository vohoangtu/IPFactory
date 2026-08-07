# Entropy UI Rescale Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the live entropy displays readable in the low regime and warn before the late phase transition, without changing any simulation behaviour.

**Architecture:** One new pure module (`shared/lib/entropyScale.ts`) owns every numeric decision — axis domain, slope, status banding — and three components plus one description string are changed to call it. The chart that currently synthesises three points from a delta is switched to real snapshot history. No PHP, no Rust.

**Tech Stack:** Next.js 16, React 19, TypeScript (strict), Recharts, TanStack React Query, Vitest + Testing Library (jsdom).

**Design spec:** `docs/superpowers/specs/2026-08-07-entropy-ui-rescale-design.md` — read it first; it carries the measurements behind every constant here.

## Global Constraints

- **Never run `npm` on the host.** This machine has no Docker; the toolchain lives in the Incus container `ipfactory` with the repo mounted at `/work`. All frontend commands take the form:
  `incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads <args>'`
- **Vitest requires `--pool=threads`** in this environment. Omitting it hangs.
- **The project does NOT install `jest-dom`.** Use plain matchers (`.not.toBeNull()`, `.toBe()`), never `toBeInTheDocument()`. Precedent: `pressurePanel.test.tsx` (P1).
- **Import features only through their public `index.ts`** (`@/features/<name>`), never internals. ESLint `no-restricted-imports` enforces this.
- TypeScript strict mode; functional components; comments in Vietnamese matching surrounding files.
- Test files live in `__tests__/` directories beside the code they cover.
- Measured constants: `SLOPE_WINDOW_TICKS = 100`, `CLIMB_SLOPE_THRESHOLD = 0.0002`. Do not change these without re-running the measurement described in the spec.
- **This plan touches no Rust and no PHP, so the golden master must NOT be rebaselined.** If you find yourself editing anything under `engine/` or `backend/`, stop — you are outside the plan.

## File Structure

| File | Responsibility |
|---|---|
| `frontend/src/shared/lib/entropyScale.ts` (create) | Every numeric decision: axis domain, slope over a window, status banding. Pure — no React, no data fetching. |
| `frontend/src/shared/lib/__tests__/entropyScale.test.ts` (create) | Unit tests for the above, including boundary pinning. |
| `frontend/src/shared/config/queryKeys.ts` (modify) | Unchanged signature; `limit` is appended by the caller so `invalidateQueries` still prefix-matches. |
| `frontend/src/features/simulation/api/queries.ts` (modify) | `snapshots` accepts `limit`; key becomes `[...qk.snapshots(id), limit]`. |
| `frontend/src/features/simulation/hooks/index.ts` (modify) | `useSnapshots` accepts `{ limit }`. |
| `frontend/src/features/chronicle/components/MetricsSparkline.tsx` (modify) | Adaptive Y domain. |
| `frontend/src/features/wavefunction/components/EntropyChart.tsx` (modify) | Real history instead of interpolated points; adaptive Y domain. |
| `frontend/src/features/wavefunction/components/WavefunctionLens.tsx` (modify) | Feeds real history to the chart. |
| `frontend/src/features/wavefunction/components/WavefunctionGauges.tsx` (modify) | Delegates banding to `entropyStatus`; renders the `climbing` state. |
| `frontend/src/shared/lib/schemaVersion.ts` (modify) | 2→3 boundary description corrected against measurement. |

---

### Task 1: The pure scale module

**Files:**
- Create: `frontend/src/shared/lib/entropyScale.ts`
- Test: `frontend/src/shared/lib/__tests__/entropyScale.test.ts`

**Interfaces:**
- Consumes: nothing.
- Produces:
  - `SLOPE_WINDOW_TICKS: number` (100)
  - `CLIMB_SLOPE_THRESHOLD: number` (0.0002)
  - `type EntropyStatus = 'calm' | 'climbing' | 'elevated' | 'critical'`
  - `interface EntropyPoint { tick: number; entropy: number }`
  - `entropyAxisDomain(values: number[]): [number, number]`
  - `entropySlope(points: EntropyPoint[], window?: number): number | null`
  - `entropyStatus(value: number, slope: number | null): EntropyStatus`

- [ ] **Step 1: Write the failing test**

Create `frontend/src/shared/lib/__tests__/entropyScale.test.ts`:

```ts
import { describe, it, expect } from 'vitest';
import {
  SLOPE_WINDOW_TICKS,
  CLIMB_SLOPE_THRESHOLD,
  entropyAxisDomain,
  entropySlope,
  entropyStatus,
} from '@/shared/lib/entropyScale';

/** Chuỗi có dốc ĐÚNG bằng `slope`/tick, dài `span` tick, kết thúc ở `end`. */
function series(end: number, slope: number, span: number) {
  const points = [];
  for (let i = span; i >= 0; i -= 1) {
    points.push({ tick: 1000 - i, entropy: end - slope * i });
  }
  return points;
}

describe('entropyAxisDomain', () => {
  it('giãn trục theo dữ liệu ở chế độ thấp', () => {
    // max 0.12 → trần 0.138, không phải 1.0
    expect(entropyAxisDomain([0.02, 0.09, 0.12])).toEqual([0, 0.12 * 1.15]);
  });

  it('giữ sàn 0.05 để thế giới khoẻ không bị phóng đại thành răng cưa', () => {
    expect(entropyAxisDomain([0.001, 0.004, 0.006])).toEqual([0, 0.05]);
  });

  it('ghim đúng 1.0 khi dữ liệu chạm trần, để trần vẫn đọc được là trần', () => {
    expect(entropyAxisDomain([0.4, 0.93, 0.995])).toEqual([0, 1]);
  });

  it('dữ liệu rỗng cho trục tối thiểu chứ không phải NaN', () => {
    expect(entropyAxisDomain([])).toEqual([0, 0.05]);
  });

  it('bỏ qua giá trị không hữu hạn', () => {
    // Viết `0.1 * 1.15` chứ không phải `0.115`: trong dấu phẩy động IEEE-754 chúng KHÁC nhau
    // (0.11499999999999999), nên hằng viết tay sẽ làm test đỏ vì lý do không liên quan đến code.
    expect(entropyAxisDomain([0.1, Number.NaN, Number.POSITIVE_INFINITY])).toEqual([0, 0.1 * 1.15]);
  });
});

describe('entropySlope', () => {
  it('trả null khi chuỗi ngắn hơn cửa sổ — không suy từ hai điểm', () => {
    expect(entropySlope(series(0.2, 0.0005, 40))).toBeNull();
  });

  it('trả null khi chỉ có một điểm', () => {
    expect(entropySlope([{ tick: 900, entropy: 0.2 }])).toBeNull();
  });

  it('đo đúng dốc mỗi tick trên cửa sổ', () => {
    const slope = entropySlope(series(0.25, 0.0005, SLOPE_WINDOW_TICKS));
    expect(slope).not.toBeNull();
    expect(slope!).toBeCloseTo(0.0005, 6);
  });

  it('dốc âm khi entropy đang giảm', () => {
    const slope = entropySlope(series(0.05, -0.0003, SLOPE_WINDOW_TICKS));
    expect(slope!).toBeCloseTo(-0.0003, 6);
  });

  it('không phụ thuộc thứ tự đầu vào', () => {
    const asc = series(0.25, 0.0005, SLOPE_WINDOW_TICKS);
    const desc = [...asc].reverse();
    expect(entropySlope(desc)).toBeCloseTo(entropySlope(asc)!, 9);
  });
});

describe('entropyStatus', () => {
  it('trần là critical', () => {
    expect(entropyStatus(0.95, null)).toBe('critical');
    expect(entropyStatus(0.7, 0.001)).toBe('critical');
  });

  it('dải giữa là elevated, bất kể dốc', () => {
    expect(entropyStatus(0.5, 0.01)).toBe('elevated');
    expect(entropyStatus(0.3, null)).toBe('elevated');
  });

  it('dải thấp mà đang leo thì báo climbing', () => {
    expect(entropyStatus(0.12, CLIMB_SLOPE_THRESHOLD)).toBe('climbing');
    expect(entropyStatus(0.12, 0.0009)).toBe('climbing');
  });

  it('ngay dưới ngưỡng vẫn là calm — ghim đúng biên', () => {
    expect(entropyStatus(0.12, CLIMB_SLOPE_THRESHOLD - 1e-9)).toBe('calm');
  });

  it('dải thấp, dốc âm hoặc phẳng là calm', () => {
    expect(entropyStatus(0.03, -0.0004)).toBe('calm');
    expect(entropyStatus(0.03, 0)).toBe('calm');
  });

  it('thiếu dữ liệu dốc thì KHÔNG suy ra climbing, nhưng dải giá trị vẫn áp dụng', () => {
    expect(entropyStatus(0.12, null)).toBe('calm');
    expect(entropyStatus(0.85, null)).toBe('critical');
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/shared/lib/__tests__/entropyScale.test.ts'
```
Expected: FAIL — `Failed to resolve import "@/shared/lib/entropyScale"`.

- [ ] **Step 3: Write minimal implementation**

Create `frontend/src/shared/lib/entropyScale.ts`:

```ts
/**
 * Thang hiển thị cho entropy, dưới ngữ nghĩa sau P2.
 *
 * ĐO ĐƯỢC (2026-08-07, genome mặc định đang chạy, kernel thật, ring 8 zone — cùng fixture
 * với engine/worldos-core/tests/heterogeneity.rs, không Ruler): entropy KHÔNG ngồi thấp như
 * ghi chú cuối P2 nói. Nó CHUYỂN PHA TRỄ — 8/10 seed giữ quanh 0.05–0.15 suốt ~1000 tick rồi
 * leo lên trần 0.93–0.97 và nằm đó; 2/10 seed đi ngược, về ~0.02. Con số "[0.02, 0.37]" trong
 * ghi chú đó thuộc về genome Task 5 (trung tâm lưới λ×κ), không phải genome đang chạy.
 *
 * Hệ quả: ngưỡng 0.3/0.7 vẫn đúng và vẫn kích hoạt. Cái thiếu là (a) độ phân giải khi entropy
 * sống trong 0.01–0.15, và (b) một tín hiệu báo trước, vì chuyển pha chỉ mất ~500 tick.
 *
 * NGƯỠNG DỐC đo trên đúng dải sẽ dùng nó (global_entropy < 0.3), n = 278 cửa sổ tiền-chuyển-pha
 * / 14982 cửa sổ yên, "tiền-chuyển-pha" = vượt 0.7 trong 300 tick kế tiếp:
 *
 *   cửa sổ 100 tick, 0.0002/tick → bắt được 78.1%, báo nhầm 14.4%   ← chọn
 *   cửa sổ 100 tick, 0.0003/tick → 65.5% / 8.6%
 *   cửa sổ 250 tick, 0.0002/tick → 48.2% / 6.6%
 *
 * Hai phân bố CHỒNG NHAU: trung vị tiền-chuyển-pha 0.000401 so với 0.000008 của cửa sổ yên,
 * nhưng p95 của cửa sổ yên là 0.000435 — trên cả trung vị kia. Không ngưỡng nào vừa nhạy vừa
 * sạch. Chọn recall vì hai loại lỗi không cùng giá: bỏ sót một chuyển pha là mất toàn bộ giá
 * trị của tín hiệu, còn báo nhầm chỉ là một chấm amber cạnh con số thật.
 *
 * Chi tiết phép đo: docs/superpowers/specs/2026-08-07-entropy-ui-rescale-design.md
 */

/** Cửa sổ đo dốc, tính bằng tick. */
export const SLOPE_WINDOW_TICKS = 100;

/** Trên mức này thì coi là đang leo về phía chuyển pha. */
export const CLIMB_SLOPE_THRESHOLD = 0.0002;

/** Trần trục tối thiểu — dưới mức này thì giãn trục chỉ khuếch đại nhiễu. */
const AXIS_MIN_HEADROOM = 0.05;

/** Khoảng đệm trên đỉnh dữ liệu. */
const AXIS_PADDING = 1.15;

/** Từ mức này coi như đã chạm trần; ghim trục về đúng 1.0. */
const CEILING = 0.99;

export type EntropyStatus = 'calm' | 'climbing' | 'elevated' | 'critical';

export interface EntropyPoint {
  tick: number;
  entropy: number;
}

/**
 * Miền trục Y cho biểu đồ entropy.
 *
 * Trục cố định [0,1] không sai về DẢI — entropy thật dùng gần hết [0,1] — nhưng ở chế độ thấp
 * nó nén mọi diễn biến vào 15% đáy khung. Trục thích ứng đổi lại: hai lần xem khác nhau không
 * so trực tiếp được, nên chỗ gọi PHẢI ghi nhãn dải hiện tại.
 */
export function entropyAxisDomain(values: number[]): [number, number] {
  const finite = values.filter((v) => Number.isFinite(v));
  if (finite.length === 0) return [0, AXIS_MIN_HEADROOM];

  const max = Math.max(...finite);
  if (max >= CEILING) return [0, 1];

  return [0, Math.max(AXIS_MIN_HEADROOM, max * AXIS_PADDING)];
}

/**
 * Dốc entropy mỗi tick trên `window` tick gần nhất, hoặc `null` khi chuỗi chưa đủ dài.
 *
 * Trả `null` chứ không ngoại suy từ hai điểm: thiếu dữ liệu không phải bằng chứng của yên,
 * cũng không phải của đang leo.
 */
export function entropySlope(
  points: EntropyPoint[],
  window: number = SLOPE_WINDOW_TICKS,
): number | null {
  if (points.length < 2) return null;

  const sorted = [...points].sort((a, b) => a.tick - b.tick);
  const last = sorted[sorted.length - 1];
  const targetTick = last.tick - window;

  if (sorted[0].tick > targetTick) return null;

  let base = sorted[0];
  for (const p of sorted) {
    if (p.tick <= targetTick) base = p;
    else break;
  }

  const span = last.tick - base.tick;
  if (span <= 0) return null;

  return (last.entropy - base.entropy) / span;
}

/**
 * Phân loại trạng thái entropy.
 *
 * Điều kiện `< 0.3` cho `climbing` KHÔNG tuỳ tiện: đó đúng là quần thể mà ngưỡng dốc được
 * hiệu chuẩn trên. Áp cùng ngưỡng đó cho vùng trên 0.3 là dùng một con số ngoài dải đã đo.
 */
export function entropyStatus(value: number, slope: number | null): EntropyStatus {
  if (value >= 0.7) return 'critical';
  if (value >= 0.3) return 'elevated';
  if (slope !== null && slope >= CLIMB_SLOPE_THRESHOLD) return 'climbing';
  return 'calm';
}
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/shared/lib/__tests__/entropyScale.test.ts'
```
Expected: PASS, all cases.

- [ ] **Step 5: Bite-check — prove the boundary test actually bites**

Temporarily change `entropyStatus` so the threshold is `>` instead of `>=`:

```ts
  if (slope !== null && slope > CLIMB_SLOPE_THRESHOLD) return 'climbing';
```

Re-run the test. Expected: the case `entropyStatus(0.12, CLIMB_SLOPE_THRESHOLD)` fails with `expected 'calm' to be 'climbing'`. Then revert to `>=` and confirm green again. Record both observations in the commit message.

- [ ] **Step 6: Commit**

```bash
git add frontend/src/shared/lib/entropyScale.ts frontend/src/shared/lib/__tests__/entropyScale.test.ts
git commit -m "feat(frontend): add the measured entropy display scale"
```

---

### Task 2: Let `useSnapshots` ask for a longer history

**Files:**
- Modify: `frontend/src/features/simulation/api/queries.ts:15-27`
- Modify: `frontend/src/features/simulation/hooks/index.ts:12-18`
- Test: `frontend/src/features/simulation/__tests__/useSnapshotsLimit.test.ts` (create)

**Interfaces:**
- Consumes: nothing from Task 1.
- Produces:
  - `simulationQueries.snapshots(universeId: number, refetchInterval?: number | false, limit?: number)`
  - `useSnapshots(universeId: number | null, options?: { limit?: number })` returning `{ snapshots, isLoading, isError }` — unchanged shape.

**Critical detail:** `qk.snapshots(id)` is also used by `invalidateQueries` at `hooks/index.ts:117`. Do **not** change the signature of `qk.snapshots`. Append `limit` to the key at the call site instead — React Query prefix-matches, so `invalidateQueries({ queryKey: qk.snapshots(id) })` keeps invalidating every limit variant. Changing the key function would silently break snapshot invalidation after creating a snapshot.

- [ ] **Step 1: Write the failing test**

Create `frontend/src/features/simulation/__tests__/useSnapshotsLimit.test.ts`:

```ts
import { describe, it, expect } from 'vitest';
import { simulationQueries } from '../api/queries';
import { qk } from '@/shared/config/queryKeys';

describe('simulationQueries.snapshots', () => {
  it('mặc định giữ nguyên limit 50 để chỗ gọi cũ không đổi hành vi', () => {
    const opts = simulationQueries.snapshots(7);
    expect(opts.queryKey).toEqual([...qk.snapshots(7), 50]);
  });

  it('limit khác cho ra queryKey khác, để hai consumer không ghi đè cache của nhau', () => {
    const short = simulationQueries.snapshots(7, 15_000, 50);
    const long = simulationQueries.snapshots(7, 15_000, 150);
    expect(short.queryKey).not.toEqual(long.queryKey);
  });

  it('queryKey vẫn bắt đầu bằng prefix qk.snapshots, để invalidateQueries còn khớp', () => {
    const opts = simulationQueries.snapshots(7, 15_000, 150);
    const prefix = qk.snapshots(7);
    expect((opts.queryKey as unknown[]).slice(0, prefix.length)).toEqual([...prefix]);
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/simulation/__tests__/useSnapshotsLimit.test.ts'
```
Expected: FAIL — the first case fails because the current key is `qk.snapshots(7)` with no limit appended.

- [ ] **Step 3: Write minimal implementation**

In `frontend/src/features/simulation/api/queries.ts`, replace the `snapshots` entry:

```ts
  /**
   * Snapshots for a universe.
   *
   * `limit` nằm SAU prefix `qk.snapshots(id)` chứ không đổi chính hàm key: chỗ
   * `invalidateQueries({ queryKey: qk.snapshots(id) })` ở hooks/index.ts dựa vào việc React
   * Query khớp theo prefix, nên đổi hàm key sẽ âm thầm làm hỏng invalidate sau khi tạo snapshot.
   */
  snapshots: (
    universeId: number,
    refetchInterval: number | false = DEFAULT_POLL_MS,
    limit = 50,
  ) =>
    queryOptions({
      queryKey: [...qk.snapshots(universeId), limit],
      queryFn: async (): Promise<Snapshot[]> => {
        const data = takeData<Snapshot[] | undefined>(
          (await apiClient.get(`/worldos/universes/${universeId}/snapshots`, { params: { limit } })).data,
        );
        return Array.isArray(data) ? data : [];
      },
      staleTime: 10_000,
      refetchInterval,
      enabled: universeId > 0,
    }),
```

In `frontend/src/features/simulation/hooks/index.ts`, replace `useSnapshots`:

```ts
export function useSnapshots(universeId: number | null, options?: { limit?: number }) {
  const { data, error, isLoading } = useQuery({
    ...simulationQueries.snapshots(universeId ?? 0, undefined, options?.limit),
    enabled: !!universeId,
  });
  return { snapshots: data ?? [], isLoading, isError: !!error };
}
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/simulation/__tests__/useSnapshotsLimit.test.ts'
```
Expected: PASS, 3 cases.

- [ ] **Step 5: Verify the existing snapshot panel still passes**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/simulation'
```
Expected: PASS — `useSnapshots(universeId)` with no options must behave exactly as before.

- [ ] **Step 6: Commit**

```bash
git add frontend/src/features/simulation/api/queries.ts frontend/src/features/simulation/hooks/index.ts frontend/src/features/simulation/__tests__/useSnapshotsLimit.test.ts
git commit -m "feat(frontend): let snapshot queries request a longer history"
```

---

### Task 3: Adaptive axis on the chronicle sparkline

**Files:**
- Modify: `frontend/src/features/chronicle/components/MetricsSparkline.tsx:13`
- Test: `frontend/src/features/chronicle/__tests__/metricsSparkline.test.tsx` (create)

**Interfaces:**
- Consumes: `entropyAxisDomain` from Task 1.
- Produces: nothing new.

**Note:** Recharts does not render measurable geometry under jsdom, so the test asserts on the computed domain passed to the axis rather than on pixels. Extract the domain into a named export so it is testable without rendering.

- [ ] **Step 1: Write the failing test**

Create `frontend/src/features/chronicle/__tests__/metricsSparkline.test.tsx`:

```tsx
import { describe, it, expect } from 'vitest';
import { sparklineDomain } from '../components/MetricsSparkline';

describe('MetricsSparkline domain', () => {
  it('giãn theo entropy VÀ stability, không chỉ một trong hai', () => {
    // stability 0.9 cao hơn entropy 0.04 → trục phải phủ được stability
    const domain = sparklineDomain([
      { tick: 1, entropy: 0.04, stability: 0.9 },
      { tick: 2, entropy: 0.05, stability: 0.92 },
    ]);
    expect(domain[1]).toBeGreaterThanOrEqual(0.92);
  });

  it('ở chế độ thấp không còn nén xuống đáy khung', () => {
    const domain = sparklineDomain([
      { tick: 1, entropy: 0.02, stability: 0.03 },
      { tick: 2, entropy: 0.025, stability: 0.031 },
    ]);
    expect(domain[1]).toBeLessThan(0.2);
  });

  it('bỏ qua điểm null mà không sinh NaN', () => {
    const domain = sparklineDomain([
      { tick: 1, entropy: null, stability: null },
      { tick: 2, entropy: 0.1, stability: null },
    ]);
    expect(Number.isFinite(domain[1])).toBe(true);
  });

  it('lịch sử rỗng vẫn cho trục hợp lệ', () => {
    const domain = sparklineDomain([]);
    expect(domain).toEqual([0, 0.05]);
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/chronicle/__tests__/metricsSparkline.test.tsx'
```
Expected: FAIL — `sparklineDomain` is not exported.

- [ ] **Step 3: Write minimal implementation**

Replace the whole of `frontend/src/features/chronicle/components/MetricsSparkline.tsx`:

```tsx
'use client';
import { Line, LineChart, ResponsiveContainer, YAxis } from 'recharts';
import type { MetricPoint } from '@/shared/types/domain';
import { entropyAxisDomain } from '@/shared/lib/entropyScale';

/**
 * Trục Y phủ CẢ hai đường (entropy và stability) — trước đây trục ghim cứng [0,1], nên ở chế
 * độ entropy thấp (0.01–0.15, thế giới khoẻ) mọi diễn biến bị nén vào đáy khung.
 */
export function sparklineDomain(history: MetricPoint[]): [number, number] {
  const values = history.flatMap((p) => [p.entropy, p.stability]).filter((v): v is number => v !== null);
  return entropyAxisDomain(values);
}

export function MetricsSparkline({ history }: { history: MetricPoint[] }) {
  if (history.length === 0) {
    return <p className="text-sm text-[var(--color-text-muted)]">Chưa có nhịp đập nào.</p>;
  }
  const domain = sparklineDomain(history);
  return (
    <div className="h-24 w-full" role="img" aria-label={`Diễn biến entropy và stability, trục 0–${domain[1].toFixed(2)}`}>
      <ResponsiveContainer width="100%" height="100%">
        <LineChart data={history} margin={{ top: 4, right: 4, bottom: 0, left: 4 }}>
          <YAxis hide domain={domain} />
          <Line type="monotone" dataKey="stability" stroke="var(--color-primary)" dot={false} strokeWidth={1.5} isAnimationActive={false} />
          <Line type="monotone" dataKey="entropy" stroke="var(--color-danger)" dot={false} strokeWidth={1.5} isAnimationActive={false} />
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
```

The `aria-label` now carries the range — that is the label the spec requires so an adaptive axis is not silently non-comparable between viewings.

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/chronicle'
```
Expected: PASS — the new file plus every existing chronicle test.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/features/chronicle/components/MetricsSparkline.tsx frontend/src/features/chronicle/__tests__/metricsSparkline.test.tsx
git commit -m "fix(frontend): stop the chronicle sparkline squashing the low regime"
```

---

### Task 4: Real history in the entropy chart

**Files:**
- Modify: `frontend/src/features/wavefunction/components/EntropyChart.tsx` (whole file)
- Modify: `frontend/src/features/wavefunction/components/WavefunctionLens.tsx:39-64`
- Test: `frontend/src/features/wavefunction/__tests__/entropyChart.test.tsx` (create)

**Interfaces:**
- Consumes: `entropyAxisDomain` (Task 1), `useSnapshots(id, { limit })` (Task 2).
- Produces: `EntropyChart` now takes `{ history: Snapshot[] }` instead of `{ wavefunction, delta }`, and exports `chartSeries(history: Snapshot[])` returning `{ name: string; entropy: number; stability: number }[]` ordered oldest→newest.

**Why the props change:** the current component builds three points out of a delta — previous, a *linearly interpolated* midpoint, and current — and labels them like a time series. That is not history; a chart of it cannot show a phase transition no matter how the axis is scaled. `GET /worldos/universes/{id}/snapshots` already returns `tick`, `entropy` and `stability_index` per snapshot, newest first.

- [ ] **Step 1: Write the failing test**

Create `frontend/src/features/wavefunction/__tests__/entropyChart.test.tsx`:

```tsx
import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import EntropyChart, { chartSeries } from '../components/EntropyChart';
import type { Snapshot } from '@/shared/types/api';

function snap(tick: number, entropy: number, stability: number): Snapshot {
  return {
    id: tick, universe_id: 1, tick, schema_version: 3, label: '', created_at: null,
    summary: '', note: '', entropy, stability_index: stability, metrics: {},
  };
}

describe('chartSeries', () => {
  it('sắp xếp cũ → mới, vì API trả mới nhất trước', () => {
    const series = chartSeries([snap(300, 0.3, 0.5), snap(100, 0.1, 0.9), snap(200, 0.2, 0.7)]);
    expect(series.map((p) => p.name)).toEqual(['T100', 'T200', 'T300']);
  });

  it('giữ đủ mọi điểm — không nội suy, không rút gọn', () => {
    const series = chartSeries([snap(1, 0.1, 0.9), snap(2, 0.2, 0.8), snap(3, 0.3, 0.7)]);
    expect(series).toHaveLength(3);
    expect(series[1].entropy).toBe(0.2);
  });

  it('lịch sử rỗng cho chuỗi rỗng', () => {
    expect(chartSeries([])).toEqual([]);
  });
});

describe('EntropyChart', () => {
  it('báo không có dữ liệu khi lịch sử rỗng', () => {
    render(<EntropyChart history={[]} />);
    expect(screen.getByText('No data available')).not.toBeNull();
  });

  it('vẽ khung khi có lịch sử', () => {
    render(<EntropyChart history={[snap(1, 0.02, 0.9), snap(2, 0.03, 0.9)]} />);
    expect(screen.queryByText('No data available')).toBeNull();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/wavefunction/__tests__/entropyChart.test.tsx'
```
Expected: FAIL — `chartSeries` is not exported and `EntropyChart` does not accept a `history` prop.

- [ ] **Step 3: Write minimal implementation**

In `frontend/src/features/wavefunction/components/EntropyChart.tsx`, replace the imports, the `Props` interface, and the `data` memo (everything from the top of the file through `const isEmpty = data.length === 0;`) with:

```tsx
'use client';

import { useMemo } from 'react';
import {
  ResponsiveContainer,
  AreaChart,
  Area,
  XAxis,
  YAxis,
  Tooltip,
  CartesianGrid,
} from 'recharts';

import SectionPanel from '@/shared/ui/SectionPanel';
import { entropyAxisDomain } from '@/shared/lib/entropyScale';
import type { Snapshot } from '@/shared/types/api';

interface Props {
  history: Snapshot[];
}

/**
 * Chuỗi thời gian THẬT từ snapshot, cũ → mới (API trả mới nhất trước).
 *
 * Bản trước dựng ba điểm từ `delta`: điểm trước, một điểm giữa NỘI SUY TUYẾN TÍNH, và điểm
 * hiện tại — rồi gắn nhãn như thể là chuỗi thời gian. Không trục nào cứu được thứ đó: một
 * chuyển pha ~500 tick không thể hiện ra trong ba điểm, mà điểm giữa lại còn là bịa.
 */
export function chartSeries(history: Snapshot[]) {
  return [...history]
    .sort((a, b) => a.tick - b.tick)
    .map((s) => ({
      name: `T${s.tick}`,
      entropy: Number(s.entropy.toFixed(4)),
      stability: Number(s.stability_index.toFixed(4)),
    }));
}

export default function EntropyChart({ history }: Props) {
  const data = useMemo(() => chartSeries(history), [history]);
  // Trục CHỈ tính từ entropy. Gộp cả stability vào là hỏng đúng mục tiêu: ở trạng thái khoẻ
  // (entropy 0.05–0.15, stability ~0.9–1.0) stability chi phối max, trục phình lên ~1.06 và
  // đường entropy lại bị nén xuống đáy — chính cái bug phase này tồn tại để sửa.
  const domain = useMemo(() => entropyAxisDomain(data.map((p) => p.entropy)), [data]);

  const isEmpty = data.length === 0;
```

Then change the heading and the `YAxis` inside the existing JSX. Heading:

```tsx
      <h3 className="mb-6 text-sm font-black uppercase tracking-[0.2em] text-slate-300">
        Entropy &amp; Stability <span className="font-normal tracking-normal text-slate-500">(trục 0–{domain[1].toFixed(2)})</span>
      </h3>
```

`YAxis` (currently `domain={[0, 1]}` at line ~100) becomes **two** axes — entropy adaptive, stability fixed. A single shared axis is what broke Task 3: with entropy at 0.05–0.15 and stability near 1.0, stability dominates and squashes entropy back into the bottom of the frame.

```tsx
            <YAxis
              yAxisId="entropy"
              stroke="#475569"
              tick={{ fill: '#64748b', fontSize: 12 }}
              domain={domain}
            />
            <YAxis yAxisId="stability" orientation="right" hide domain={[0, 1]} />
```

Then give each `Area` its axis — the entropy `Area` gets `yAxisId="entropy"`, the stability `Area` gets `yAxisId="stability"`. Leave the gradients, `CartesianGrid`, `XAxis` and `Tooltip` untouched.

**Test this specifically:** a case with entropy around 0.05–0.15 and stability around 0.9–1.0 must leave the entropy domain small (well under 0.3). Make it bite — confirm it fails if the domain is computed over both series.

- [ ] **Step 4: Update the lens to supply real history**

In `frontend/src/features/wavefunction/components/WavefunctionLens.tsx`:

Add the import (top of file, with the other feature imports):

```tsx
import { useSnapshots } from '@/features/simulation';
```

Replace the `useStateDelta` line at `:43`:

```tsx
  // 150 snapshot đủ phủ cửa sổ dốc 100 tick với biên; `snapshot_interval` mặc định là 1.
  const { snapshots, isLoading: histLoading, isError: histError } = useSnapshots(universeId, { limit: 150 });
```

Update the two aggregate flags:

```tsx
  const isInitialLoad = wfLoading && massLoading && afLoading && histLoading;
  const isError = wfError || massError || afError || histError;
```

And the render site:

```tsx
            <EntropyChart history={snapshots} />
```

Remove `useStateDelta` from this file's import list. Keep it exported from `features/wavefunction/index.ts` — it is public API and removing it is outside this plan's scope.

- [ ] **Step 5: Run tests to verify they pass**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/wavefunction'
```
Expected: PASS — the new chart tests plus every existing wavefunction test.

- [ ] **Step 6: Typecheck, because props changed across files**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run check'
```
Expected: clean. A `useStateDelta`-unused error here means step 4's import cleanup was missed.

- [ ] **Step 7: Commit**

```bash
git add frontend/src/features/wavefunction/components/EntropyChart.tsx frontend/src/features/wavefunction/components/WavefunctionLens.tsx frontend/src/features/wavefunction/__tests__/entropyChart.test.tsx
git commit -m "fix(frontend): plot real snapshot history instead of an interpolated midpoint"
```

---

### Task 5: The climbing state on the gauge

**Files:**
- Modify: `frontend/src/features/wavefunction/components/WavefunctionGauges.tsx:15-19,33-51`
- Modify: `frontend/src/features/wavefunction/components/WavefunctionLens.tsx` (pass history down)
- Test: `frontend/src/features/wavefunction/__tests__/wavefunctionGauges.test.tsx` (create)

**Interfaces:**
- Consumes: `entropyStatus`, `entropySlope`, `EntropyPoint` (Task 1); `Snapshot` history (Task 4).
- Produces: `WavefunctionGauges` gains a `history: Snapshot[]` prop; exports `entropyGauge(entropy: number, history: Snapshot[]): { tone: 'cyan' | 'amber' | 'danger'; meta: string }`.

- [ ] **Step 1: Write the failing test**

Create `frontend/src/features/wavefunction/__tests__/wavefunctionGauges.test.tsx`:

```tsx
import { describe, it, expect } from 'vitest';
import { entropyGauge } from '../components/WavefunctionGauges';
import type { Snapshot } from '@/shared/types/api';

function history(endTick: number, endEntropy: number, slope: number, span: number): Snapshot[] {
  const out: Snapshot[] = [];
  for (let i = span; i >= 0; i -= 1) {
    out.push({
      id: i, universe_id: 1, tick: endTick - i, schema_version: 3, label: '', created_at: null,
      summary: '', note: '', entropy: endEntropy - slope * i, stability_index: 0.9, metrics: {},
    });
  }
  return out;
}

describe('entropyGauge', () => {
  it('trần vẫn là đỏ — ngưỡng 0.7 KHÔNG bị nới', () => {
    expect(entropyGauge(0.93, []).tone).toBe('danger');
  });

  it('dải giữa là amber', () => {
    expect(entropyGauge(0.45, []).tone).toBe('amber');
  });

  it('thấp và phẳng là cyan', () => {
    expect(entropyGauge(0.03, history(1000, 0.03, 0, 120)).tone).toBe('cyan');
  });

  it('thấp nhưng đang leo thì chuyển amber, dù giá trị vẫn dưới 0.3', () => {
    const g = entropyGauge(0.12, history(1000, 0.12, 0.0005, 120));
    expect(g.tone).toBe('amber');
  });

  it('trạng thái đang leo nói rõ dốc, không chỉ đổi màu im lặng', () => {
    const g = entropyGauge(0.12, history(1000, 0.12, 0.0005, 120));
    expect(g.meta).toContain('leo');
  });

  it('lịch sử ngắn hơn cửa sổ thì KHÔNG đoán là đang leo', () => {
    expect(entropyGauge(0.12, history(1000, 0.12, 0.0009, 20)).tone).toBe('cyan');
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/wavefunction/__tests__/wavefunctionGauges.test.tsx'
```
Expected: FAIL — `entropyGauge` is not exported.

- [ ] **Step 3: Write minimal implementation**

In `frontend/src/features/wavefunction/components/WavefunctionGauges.tsx`, add the imports:

```tsx
import { entropySlope, entropyStatus } from '@/shared/lib/entropyScale';
import type { Snapshot } from '@/shared/types/api';
```

Replace `entropyTone` (lines 15-19) with:

```tsx
/**
 * Màu và chú thích cho gauge entropy.
 *
 * Ngưỡng 0.3/0.7 GIỮ NGUYÊN — đo được là chúng vẫn đúng và vẫn kích hoạt: 8/10 seed chạy lên
 * trần 0.93–0.97. Cái thêm vào là bậc "đang leo": giá trị còn thấp nhưng dốc đã vượt ngưỡng đo
 * được, tức chuyển pha nhiều khả năng đang tới trong vài trăm tick. Bắt được 78%, báo nhầm 14%
 * — nên nó là chú ý, không phải báo động, và con số thật luôn hiện ngay bên cạnh.
 */
export function entropyGauge(
  entropy: number,
  history: Snapshot[],
): { tone: GaugeTone; meta: string } {
  const slope = entropySlope(history.map((s) => ({ tick: s.tick, entropy: s.entropy })));
  const status = entropyStatus(entropy, slope);

  if (status === 'critical') return { tone: 'danger', meta: 'Ở trần — hệ đã mất trật tự' };
  if (status === 'elevated') return { tone: 'amber', meta: 'Dải giữa' };
  if (status === 'climbing') {
    const perThousand = ((slope ?? 0) * 1000).toFixed(3);
    return { tone: 'amber', meta: `Đang leo (+${perThousand}/1000 tick)` };
  }
  return { tone: 'cyan', meta: 'Ổn định' };
}
```

Change the component signature and the entropy card. Props:

```tsx
interface Props {
  wavefunction: WavefunctionData | undefined;
  informationalMass: InformationalMass | undefined;
  history: Snapshot[];
}

export default function WavefunctionGauges({ wavefunction, informationalMass, history }: Props) {
```

Entropy `GaugeCard` (replacing lines 43-51):

```tsx
      <GaugeCard
        label="Entropy"
        value={entropy.toFixed(3)}
        meta={`${entropyGauge(entropy, history).meta} · Attractor: ${wf?.active_attractor ?? '—'}`}
        icon={Activity}
        tone={entropyGauge(entropy, history).tone}
        progress={entropy}
        index={0}
      />
```

In `WavefunctionLens.tsx`, pass the history already fetched in Task 4:

```tsx
            <WavefunctionGauges wavefunction={wavefunction} informationalMass={informationalMass} history={snapshots} />
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/features/wavefunction'
```
Expected: PASS.

- [ ] **Step 5: Bite-check — prove the climbing test bites**

Temporarily make `entropyGauge` ignore the slope by returning `{ tone: 'cyan', meta: 'Ổn định' }` for every `status === 'climbing'`. Re-run. Expected: the two climbing cases fail (`expected 'cyan' to be 'amber'`). Revert, confirm green, and record both in the commit message.

- [ ] **Step 6: Commit**

```bash
git add frontend/src/features/wavefunction/components/WavefunctionGauges.tsx frontend/src/features/wavefunction/components/WavefunctionLens.tsx frontend/src/features/wavefunction/__tests__/wavefunctionGauges.test.tsx
git commit -m "feat(frontend): warn on the gauge before entropy transitions"
```

---

### Task 6: Correct the schema boundary description

**Files:**
- Modify: `frontend/src/shared/lib/schemaVersion.ts:8-9,18-20`
- Modify: `frontend/src/shared/lib/__tests__/schemaVersion.test.ts` (add one case)

**Interfaces:**
- Consumes: nothing.
- Produces: nothing new. `schemaBoundaryMessage` keeps its signature.

**Why:** the 2→3 description tells the user entropy "now sits at the drift/lambda equilibrium (~0.02–0.37)". That is the superseded Task 5 figure, shown as user-facing text about the system being viewed. The existing test asserts `toContain('entropy')`, which the corrected wording still satisfies.

- [ ] **Step 1: Write the failing test**

Add to `frontend/src/shared/lib/__tests__/schemaVersion.test.ts`, inside the top-level `describe('schemaVersion', ...)`:

```ts
  it('mô tả ranh giới 2→3 không dùng lại con số đã bị bác bỏ', () => {
    const msg = schemaBoundaryMessage([2, 3]);
    expect(msg).not.toBeNull();
    // "0.02–0.37" là số của genome Task 5, không phải genome đang chạy.
    expect(msg).not.toContain('0.37');
    expect(msg).toContain('chuyển pha');
  });
```

- [ ] **Step 2: Run test to verify it fails**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/shared/lib/__tests__/schemaVersion.test.ts'
```
Expected: FAIL — the message still contains `0.37` and does not contain `chuyển pha`.

- [ ] **Step 3: Write minimal implementation**

In `frontend/src/shared/lib/schemaVersion.ts`, replace lines 8-9 of the header comment:

```ts
 * 3 — sau P2: entropy có sink vô điều kiện. Trước đó mọi zone ghim ở trần 1.0 từ
 *     khoảng tick 330 trở đi; giờ nó giữ thấp ~1000 tick rồi phần lớn thế giới CHUYỂN PHA
 *     lên trần (đo 2026-08-07: 8/10 seed), một số ít đi ngược về ~0.02.
```

And the `2-3` entry in `BOUNDARY_DESCRIPTIONS`:

```ts
  '2-3':
    'entropy trước đây ghim ở trần 1.0 từ khoảng tick 330 trở đi; giờ nó giữ thấp ' +
    'khoảng một nghìn tick rồi thường chuyển pha lên trần.',
```

- [ ] **Step 4: Run test to verify it passes**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads src/shared/lib/__tests__/schemaVersion.test.ts'
```
Expected: PASS — including the pre-existing `toContain('entropy')` case, which the new wording still satisfies.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/shared/lib/schemaVersion.ts frontend/src/shared/lib/__tests__/schemaVersion.test.ts
git commit -m "fix(frontend): describe the 2 to 3 boundary from measurement"
```

---

### Task 7: Full gate and session record

**Files:**
- Modify: `.dev_status.md` (add a section at the top)

**Interfaces:**
- Consumes: everything above.
- Produces: nothing.

- [ ] **Step 1: Run the full frontend suite**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run test -- --pool=threads'
```
Expected: PASS. Baseline before this plan was **46 files / 183 tests**; expect roughly 51 files and about 210 tests. Record the exact numbers — do not paste the baseline.

- [ ] **Step 2: Typecheck and lint**

Run:
```bash
incus exec ipfactory -- bash -lc 'cd /work/frontend && npm run check'
```
Expected: clean (tsc + eslint).

- [ ] **Step 3: Confirm nothing outside the frontend changed**

Run:
```bash
git diff --stat main -- engine/ backend/
```
Expected: **empty output.** Any line here means the plan was exceeded and the golden master question is back on the table.

- [ ] **Step 4: Update `.dev_status.md`**

Add a section at the very top, above the 2026-08-07 debt-cleanup entry, recording: what shipped; that the phase's original premise was wrong and how it was re-measured; the measured recall/false-alarm of the climb signal with its sample size; the final suite numbers; and — carried forward, still unfixed — the `global_entropy` phase lag in `systems/mod.rs` and the missing `autopoiesis` key in `config/worldos.php`.

Do not describe the climb signal as a prediction, and do not round 78%/14% into "reliable".

- [ ] **Step 5: Commit**

```bash
git add .dev_status.md
git commit -m "docs: record the entropy UI rescale session"
```

---

## Self-Review

**Spec coverage:**

| Spec requirement | Task |
|---|---|
| `entropyAxisDomain`, floor 0.05, ×1.15, pin at ceiling | 1 |
| `SLOPE_WINDOW_TICKS = 100`, `CLIMB_SLOPE_THRESHOLD = 0.0002` with the measurement table in the doc comment | 1 |
| `entropySlope` returns `null` below the window | 1 |
| `entropyStatus` four bands; `climbing` only below 0.3 | 1 |
| `useSnapshots` gains `limit`, default 50 unchanged | 2 |
| `MetricsSparkline` adaptive domain | 3 |
| `EntropyChart` real history, adaptive domain, `limit: 150` | 4 |
| `WavefunctionGauges` delegates banding, renders `climbing` | 5 |
| `schemaVersion.ts` 2→3 description corrected | 6 |
| Range labelled on every frame (adaptive-axis risk mitigation) | 3 (aria-label), 4 (heading) |
| Plain matchers, no `jest-dom` | all test steps |
| No golden master rebaseline | 7 step 3 |
| Bite-checks are real, not reasoned | 1 step 5, 5 step 5 |

**Placeholder scan:** no TBD/TODO; every code step carries the actual code; no "similar to Task N".

**Type consistency:** `EntropyPoint {tick, entropy}` (Task 1) is what Task 5 maps snapshots into. `entropyGauge` returns `GaugeTone`, the type already declared at `WavefunctionGauges.tsx:13`. `chartSeries` (Task 4) takes `Snapshot[]`, matching what `useSnapshots` returns from Task 2. `sparklineDomain` (Task 3) takes `MetricPoint[]`, whose `entropy`/`stability` are `number | null` — the implementation filters nulls before calling `entropyAxisDomain(number[])`.

**Known gap, deliberate:** the spec's out-of-scope items (`global_entropy` phase lag, missing `autopoiesis` config key) have no task by design; Task 7 step 4 carries them forward as recorded debt.
