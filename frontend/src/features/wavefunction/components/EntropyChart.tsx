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
import { entropyAxisDomain, formatEntropyTick } from '@/shared/lib/entropyScale';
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

/**
 * Trục CHỈ tính từ entropy. Gộp cả stability vào là hỏng đúng mục tiêu: ở trạng thái khoẻ
 * (entropy 0.05–0.15, stability ~0.9–1.0) stability chi phối max, trục phình lên ~1.06 và
 * đường entropy lại bị nén xuống đáy — chính cái bug phase này tồn tại để sửa.
 */
export function entropyChartDomain(history: Snapshot[]): [number, number] {
  return entropyAxisDomain(chartSeries(history).map((p) => p.entropy));
}

export default function EntropyChart({ history }: Props) {
  const data = useMemo(() => chartSeries(history), [history]);
  const domain = useMemo(() => entropyChartDomain(history), [history]);

  const isEmpty = data.length === 0;

  return (
    <SectionPanel>
      <h3 className="mb-6 text-sm font-black uppercase tracking-[0.2em] text-slate-300">
        Entropy &amp; Stability <span className="font-normal tracking-normal text-slate-500">(trục 0–{domain[1].toFixed(2)})</span>
      </h3>

      {isEmpty ? (
        <div className="flex h-[300px] items-center justify-center text-sm text-slate-500">
          No data available
        </div>
      ) : (
        <ResponsiveContainer width="100%" height={300}>
          <AreaChart data={data}>
            <defs>
              <linearGradient id="cyanGradient" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#22d3ee" stopOpacity={0.3} />
                <stop offset="95%" stopColor="#22d3ee" stopOpacity={0} />
              </linearGradient>
              <linearGradient id="roseGradient" x1="0" y1="0" x2="0" y2="1">
                <stop offset="5%" stopColor="#f43f5e" stopOpacity={0.3} />
                <stop offset="95%" stopColor="#f43f5e" stopOpacity={0} />
              </linearGradient>
            </defs>
            <CartesianGrid strokeDasharray="3 3" stroke="#1e293b" />
            <XAxis
              dataKey="name"
              stroke="#475569"
              tick={{ fill: '#64748b', fontSize: 12 }}
            />
            <YAxis
              yAxisId="entropy"
              stroke="#475569"
              tick={{ fill: '#64748b', fontSize: 12 }}
              domain={domain}
              tickFormatter={formatEntropyTick}
            />
            <YAxis yAxisId="stability" orientation="right" hide domain={[0, 1]} />
            <Tooltip
              contentStyle={{
                backgroundColor: '#0f0f12',
                border: '1px solid #1e293b',
                borderRadius: 12,
                color: '#e2e8f0',
              }}
            />
            <Area
              type="monotone"
              dataKey="entropy"
              yAxisId="entropy"
              stroke="#f43f5e"
              strokeWidth={2}
              fill="url(#roseGradient)"
              name="Entropy"
            />
            <Area
              type="monotone"
              dataKey="stability"
              yAxisId="stability"
              stroke="#22d3ee"
              strokeWidth={2}
              fill="url(#cyanGradient)"
              name="Stability"
            />
          </AreaChart>
        </ResponsiveContainer>
      )}
    </SectionPanel>
  );
}
