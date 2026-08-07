'use client';
import { Line, LineChart, ResponsiveContainer, YAxis } from 'recharts';
import type { MetricPoint } from '@/shared/types/domain';
import { entropyAxisDomain } from '@/shared/lib/entropyScale';

/**
 * Trục entropy thích ứng riêng biệt từ stability. Trước đây một trục chung ghim cứng [0,1]
 * nên khi entropy thấp (0.01–0.15, thế giới khoẻ), stability cao (0.9+), trục kéo theo
 * stability lên 1.0+ và nén entropy xuống đáy. Hai trục riêng lẻ: entropy thích ứng theo
 * diễn biến của entropy; stability cố định [0,1] vì nó luôn bò trong dải đó.
 */
export function sparklineDomain(history: MetricPoint[]): [number, number] {
  const entropy = history.map((p) => p.entropy).filter((v): v is number => v !== null);
  return entropyAxisDomain(entropy);
}

export function MetricsSparkline({ history }: { history: MetricPoint[] }) {
  if (history.length === 0) {
    return <p className="text-sm text-[var(--color-text-muted)]">Chưa có nhịp đập nào.</p>;
  }
  const entropyDomain = sparklineDomain(history);
  return (
    <div className="w-full">
      <div className="h-24 w-full" role="img" aria-label={`Diễn biến entropy (trục 0–${entropyDomain[1].toFixed(2)}), stability (trục 0–1)`}>
        <ResponsiveContainer width="100%" height="100%">
          <LineChart data={history} margin={{ top: 4, right: 4, bottom: 0, left: 4 }}>
            <YAxis hide yAxisId="entropy" domain={entropyDomain} />
            <YAxis hide yAxisId="stability" domain={[0, 1]} />
            <Line type="monotone" dataKey="stability" yAxisId="stability" stroke="var(--color-primary)" dot={false} strokeWidth={1.5} isAnimationActive={false} />
            <Line type="monotone" dataKey="entropy" yAxisId="entropy" stroke="var(--color-danger)" dot={false} strokeWidth={1.5} isAnimationActive={false} />
          </LineChart>
        </ResponsiveContainer>
      </div>
      {/* Cả hai YAxis đều `hide` — dải trục thích ứng trước đây chỉ tới được aria-label,
          nên người dùng có thị lực không thấy trục đang co giãn giữa hai lần xem. Dòng chữ
          nhỏ này là bản hiển thị của cùng thông tin, giữ layout sparkline nhỏ gọn. */}
      <p className="mt-0.5 text-[10px] text-[var(--color-text-muted)]">
        Entropy trục 0–{entropyDomain[1].toFixed(2)}
      </p>
    </div>
  );
}
