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
