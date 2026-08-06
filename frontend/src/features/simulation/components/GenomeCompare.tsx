'use client';

import type { KernelGenome } from '@/shared/types/api';

interface GenomeCompareProps {
  left: KernelGenome;
  right: KernelGenome;
  leftLabel: string;
  rightLabel: string;
}

/**
 * So hai genome cạnh nhau, đánh dấu những chiều khác nhau.
 *
 * Mười chiều: năm chiều gốc, cộng năm chiều thêm ở P2 (hiệu chuẩn genome) —
 * xem docs/superpowers/plans/2026-08-06-worldos-math-p2-genome-calibration.md
 */
export function GenomeCompare({ left, right, leftLabel, rightLabel }: GenomeCompareProps) {
  const keys = Object.keys(left) as (keyof KernelGenome)[];

  return (
    <table className="w-full text-xs">
      <thead>
        <tr className="text-neutral-400">
          <th className="py-1 text-left font-medium">Chiều</th>
          <th className="py-1 text-right font-medium">{leftLabel}</th>
          <th className="py-1 text-right font-medium">{rightLabel}</th>
        </tr>
      </thead>
      <tbody>
        {keys.map((key) => {
          const a = left[key];
          const b = right[key];
          const changed = Math.abs(a - b) > 1e-9;
          return (
            <tr
              key={key}
              data-testid={changed ? 'genome-row-changed' : 'genome-row'}
              className={changed ? 'text-amber-400' : 'text-neutral-300'}
            >
              <td className="py-1 font-mono">{key}</td>
              <td className="py-1 text-right tabular-nums">{a.toFixed(4)}</td>
              <td className="py-1 text-right tabular-nums">{b.toFixed(4)}</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
