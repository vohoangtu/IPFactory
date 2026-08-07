'use client';

import { Activity, Shield, AlertTriangle, Database } from 'lucide-react';

import GaugeCard from '@/shared/ui/GaugeCard';
import type { WavefunctionData, InformationalMass, Snapshot } from '@/shared/types/api';
import { entropySlope, entropyStatus } from '@/shared/lib/entropyScale';

interface Props {
  wavefunction: WavefunctionData | undefined;
  informationalMass: InformationalMass | undefined;
  history: Snapshot[];
}

type GaugeTone = 'cyan' | 'amber' | 'danger' | 'emerald' | 'violet';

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

function stabilityTone(v: number): GaugeTone {
  if (v > 0.5) return 'emerald';
  if (v < 0.3) return 'danger';
  return 'amber';
}

function collapseTone(v: number): GaugeTone {
  if (v > 0.5) return 'danger';
  if (v < 0.2) return 'emerald';
  return 'amber';
}

export default function WavefunctionGauges({ wavefunction, informationalMass, history }: Props) {
  const wf = wavefunction?.wavefunction;

  const entropy  = wf?.entropy ?? 0;
  const stability = wf?.stability_index ?? 0;
  const collapse  = wf?.collapse_probability ?? 0;
  const mass      = informationalMass?.informational_mass ?? 0;

  // Tính một lần — dùng lại cho cả meta lẫn tone thay vì đo dốc trên tới 150 điểm hai lần mỗi render.
  const entropyGaugeResult = entropyGauge(entropy, history);

  return (
    <div className="grid grid-cols-1 gap-5 md:grid-cols-2 xl:grid-cols-4">
      <GaugeCard
        label="Entropy"
        value={entropy.toFixed(3)}
        meta={`${entropyGaugeResult.meta} · Attractor: ${wf?.active_attractor ?? '—'}`}
        icon={Activity}
        tone={entropyGaugeResult.tone}
        progress={entropy}
        index={0}
      />
      <GaugeCard
        label="Stability"
        value={stability.toFixed(3)}
        meta={`Density: ${(wf?.information_density ?? 0).toFixed(2)}`}
        icon={Shield}
        tone={stabilityTone(stability)}
        progress={stability}
        index={1}
      />
      <GaugeCard
        label="Collapse Probability"
        value={(collapse * 100).toFixed(1) + '%'}
        meta={collapse > 0.5 ? 'High risk' : 'Stable'}
        icon={AlertTriangle}
        tone={collapseTone(collapse)}
        progress={collapse}
        index={2}
      />
      <GaugeCard
        label="Informational Mass"
        value={mass.toFixed(2)}
        meta={`Risk: ${informationalMass?.singularity_risk ?? '—'}`}
        icon={Database}
        tone="violet"
        index={3}
      />
    </div>
  );
}
