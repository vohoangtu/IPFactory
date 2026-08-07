import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { MetricsSparkline, sparklineDomain } from '../components/MetricsSparkline';

describe('MetricsSparkline domain', () => {
  it('entropy axis thích ứng độc lập với stability', () => {
    // Trục entropy phải thích ứng theo entropy, không theo stability cao
    const domain = sparklineDomain([
      { tick: 1, entropy: 0.04, stability: 0.9 },
      { tick: 2, entropy: 0.05, stability: 0.92 },
    ]);
    // Domain phủ entropy, không phủ stability
    expect(domain[0]).toBe(0);
    expect(domain[1]).toBeLessThan(0.1);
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

  it('stability cao không kéo trục entropy lên', () => {
    // Trường hợp thực tế: entropy thấp (0.05–0.15 — thế giới khoẻ), stability cao (0.9–1.0)
    // Trục entropy phải nhỏ để diễn biến entropy vẫn đọc được, không phình lên theo stability
    const domain = sparklineDomain([
      { tick: 1, entropy: 0.05, stability: 0.9 },
      { tick: 2, entropy: 0.15, stability: 0.95 },
      { tick: 3, entropy: 0.10, stability: 0.98 },
    ]);
    expect(domain[1]).toBeLessThan(0.3);
  });
});

describe('MetricsSparkline render', () => {
  it('hiện dải trục entropy bằng chữ, không chỉ trong aria-label — cả hai YAxis đều `hide` nên người dùng có thị lực không có cách nào khác để thấy trục đang co giãn', () => {
    render(
      <MetricsSparkline
        history={[
          { tick: 1, entropy: 0.05, stability: 0.9 },
          { tick: 2, entropy: 0.15, stability: 0.95 },
        ]}
      />,
    );
    const domain = sparklineDomain([
      { tick: 1, entropy: 0.05, stability: 0.9 },
      { tick: 2, entropy: 0.15, stability: 0.95 },
    ]);
    expect(screen.getByText(`Entropy trục 0–${domain[1].toFixed(2)}`)).not.toBeNull();
  });
});
