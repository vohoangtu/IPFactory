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
