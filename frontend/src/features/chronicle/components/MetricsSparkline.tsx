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
