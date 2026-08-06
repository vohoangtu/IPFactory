'use client';

const PRESSURE_LABELS: Record<string, string> = {
  war: 'War',
  economic: 'Economic',
  religious: 'Religious',
  migration: 'Migration',
  innovation: 'Innovation',
};

interface PressurePanelProps {
  pressures: Record<string, number>;
}

/**
 * Năm trường áp lực từ PotentialFieldEngine.
 * Trước P1 chúng luôn bằng 0 (engine chỉ có decay, không có nguồn) nên không
 * được hiển thị. Xem docs/superpowers/plans/2026-08-04-worldos-math-p1-heterogeneity.md
 */
export function PressurePanel({ pressures }: PressurePanelProps) {
  const entries = Object.entries(PRESSURE_LABELS)
    .map(([key, label]) => ({ key, label, value: pressures[key] ?? 0 }))
    .filter((e) => e.value > 0);

  if (entries.length === 0) {
    return (
      <p className="text-xs text-neutral-500">Không có áp lực nào đang hoạt động.</p>
    );
  }

  return (
    <ul className="flex flex-col gap-2">
      {entries.map(({ key, label, value }) => (
        <li key={key} className="flex items-center gap-3">
          <span className="w-24 shrink-0 text-xs text-neutral-400">{label}</span>
          <span
            className="h-1.5 flex-1 overflow-hidden rounded-full bg-neutral-800"
            role="presentation"
          >
            <span
              className="block h-full rounded-full bg-amber-500"
              style={{ width: `${Math.min(100, Math.round(value * 100))}%` }}
            />
          </span>
          <span className="w-10 shrink-0 text-right text-xs tabular-nums text-neutral-300">
            {Math.round(value * 100)}%
          </span>
        </li>
      ))}
    </ul>
  );
}
