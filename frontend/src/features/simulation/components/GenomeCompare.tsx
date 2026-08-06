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
 *
 * `left`/`right` được khai kiểu `KernelGenome` (đủ mười khoá), nhưng dữ liệu
 * thật đi qua JSON không được TypeScript ràng buộc ở runtime — universe đã
 * từng mutate qua đường cũ có thể mang thêm khoá, hoặc backend/adapter khác
 * có thể thiếu khoá. Đọc bằng union khoá của CẢ HAI vế + guard `undefined`
 * thay vì tin `Object.keys(left)` một phía, để một lệch hình dạng thoái hoá
 * thành một hàng rỗng thấy được thay vì `TypeError` sập cả panel.
 */
export function GenomeCompare({ left, right, leftLabel, rightLabel }: GenomeCompareProps) {
  const leftMap = left as unknown as Record<string, number>;
  const rightMap = right as unknown as Record<string, number>;
  const keys = Array.from(new Set([...Object.keys(leftMap), ...Object.keys(rightMap)]));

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
          const a = leftMap[key];
          const b = rightMap[key];
          const changed = a === undefined || b === undefined || Math.abs(a - b) > 1e-9;
          return (
            <tr
              key={key}
              data-testid={changed ? 'genome-row-changed' : 'genome-row'}
              className={changed ? 'text-amber-400' : 'text-neutral-300'}
            >
              <td className="py-1 font-mono">{key}</td>
              <td className="py-1 text-right tabular-nums">{a !== undefined ? a.toFixed(4) : '—'}</td>
              <td className="py-1 text-right tabular-nums">{b !== undefined ? b.toFixed(4) : '—'}</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
