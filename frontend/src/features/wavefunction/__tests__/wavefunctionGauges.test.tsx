import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import WavefunctionGauges, { entropyGauge } from '../components/WavefunctionGauges';
import type { Snapshot, WavefunctionData } from '@/shared/types/api';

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

describe('WavefunctionGauges render — trạng thái climbing', () => {
  // Thiết kế yêu cầu render test cho gauge ở trạng thái `climbing`; trước bản vá này
  // file chỉ unit-test `entropyGauge` (hàm thuần), chưa từng render `WavefunctionGauges`
  // nên không gì đảm bảo chuỗi meta thực sự tới được DOM qua GaugeCard.
  it('chú thích "đang leo" tới được DOM, không chỉ đúng ở tầng hàm thuần', () => {
    const wavefunction: WavefunctionData = {
      universe_id: 1,
      tick: 1000,
      wavefunction: {
        entropy: 0.12,
        stability_index: 0.9,
        information_density: 0.5,
        active_attractor: 'order',
        collapse_probability: 0.1,
        fields: {},
        pressures: {},
      },
      causal_topology: {
        ancestor_ids: [],
        residual_seeds: [],
        inherited_attractor: 'order',
      },
      autopoiesis: {
        enabled: false,
        entropy_threshold: 0.7,
        mutation_history_size: 0,
        last_mutation_vector: null,
      },
    };

    render(
      <WavefunctionGauges
        wavefunction={wavefunction}
        informationalMass={undefined}
        history={history(1000, 0.12, 0.0005, 120)}
      />,
    );

    expect(screen.getByText(/Đang leo/)).not.toBeNull();
  });
});
