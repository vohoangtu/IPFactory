import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import EntropyChart, { chartSeries, entropyChartDomain } from '../components/EntropyChart';
import type { Snapshot } from '@/shared/types/api';

function snap(tick: number, entropy: number, stability: number): Snapshot {
  return {
    id: tick, universe_id: 1, tick, schema_version: 3, label: '', created_at: null,
    summary: '', note: '', entropy, stability_index: stability, metrics: {},
  };
}

describe('chartSeries', () => {
  it('sắp xếp cũ → mới, vì API trả mới nhất trước', () => {
    const series = chartSeries([snap(300, 0.3, 0.5), snap(100, 0.1, 0.9), snap(200, 0.2, 0.7)]);
    expect(series.map((p) => p.name)).toEqual(['T100', 'T200', 'T300']);
  });

  it('giữ đủ mọi điểm — không nội suy, không rút gọn', () => {
    const series = chartSeries([snap(1, 0.1, 0.9), snap(2, 0.2, 0.8), snap(3, 0.3, 0.7)]);
    expect(series).toHaveLength(3);
    expect(series[1].entropy).toBe(0.2);
  });

  it('lịch sử rỗng cho chuỗi rỗng', () => {
    expect(chartSeries([])).toEqual([]);
  });
});

describe('entropyChartDomain', () => {
  it('stability cao không kéo trục entropy lên', () => {
    // Trường hợp thực tế: entropy thấp (0.05–0.15 — thế giới khoẻ), stability cao (0.9–1.0).
    // Trục entropy phải nhỏ để diễn biến entropy vẫn đọc được, không phình lên theo stability
    // — đây chính là regression Task 3 đã phải vá: một trục chung tính trên cả hai chuỗi sẽ
    // để stability chi phối max và nén entropy xuống đáy.
    const domain = entropyChartDomain([
      snap(1, 0.05, 0.9),
      snap(2, 0.15, 0.95),
      snap(3, 0.1, 0.98),
    ]);
    expect(domain[1]).toBeLessThan(0.3);
  });
});

describe('EntropyChart', () => {
  it('báo không có dữ liệu khi lịch sử rỗng', () => {
    render(<EntropyChart history={[]} />);
    expect(screen.getByText('No data available')).not.toBeNull();
  });

  it('vẽ khung khi có lịch sử', () => {
    render(<EntropyChart history={[snap(1, 0.02, 0.9), snap(2, 0.03, 0.9)]} />);
    expect(screen.queryByText('No data available')).toBeNull();
  });
});
