import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { GenomeCompare } from '@/features/simulation';
import type { KernelGenome } from '@/shared/types/api';

const baseline: KernelGenome = {
  diffusion_rate: 0.05,
  entropy_coefficient: 1.0,
  mutation_rate: 0.05,
  attractor_gravity: 1.0,
  complexity_bonus: 1.0,
  entropy_sink_rate: 0.008,
  entropy_order_coupling: 2.0,
  param_spread: 0.5,
  myth_decay_per_tick: 0.995,
  scar_decay_per_tick: 0.995,
};

const candidate: KernelGenome = { ...baseline, diffusion_rate: 0.12, entropy_sink_rate: 0.011 };

// Dự án không cài jest-dom, nên dùng matcher thuần (queryBy… / textContent)
// thay cho toBeInTheDocument() mà brief viết.
describe('GenomeCompare', () => {
  it('hiển thị cả mười chiều của genome', () => {
    render(<GenomeCompare left={baseline} right={candidate} leftLabel="Baseline" rightLabel="Ứng viên" />);
    for (const key of Object.keys(baseline)) {
      expect(screen.getByText(key)).not.toBeNull();
    }
  });

  it('đánh dấu những chiều khác nhau', () => {
    render(<GenomeCompare left={baseline} right={candidate} leftLabel="Baseline" rightLabel="Ứng viên" />);
    const changed = screen.getAllByTestId('genome-row-changed');
    expect(changed).toHaveLength(2);
  });

  it('không đánh dấu gì khi hai genome giống hệt', () => {
    render(<GenomeCompare left={baseline} right={baseline} leftLabel="A" rightLabel="B" />);
    expect(screen.queryAllByTestId('genome-row-changed')).toHaveLength(0);
  });

  it('hiển thị nhãn của hai cột', () => {
    render(<GenomeCompare left={baseline} right={candidate} leftLabel="Baseline" rightLabel="Ứng viên" />);
    expect(screen.getByText('Baseline')).not.toBeNull();
    expect(screen.getByText('Ứng viên')).not.toBeNull();
  });

  // Fix round 1: universe đã mutate qua GenomeAdaptationService/UniverseMutationAction có thể
  // mang khoá cũ (cohesion_bonus/cognitive_bias) mà genome mặc định đã hiệu chuẩn không có.
  // Backend giờ lọc khoá đó ra trước khi trả về, nhưng component phải tự vệ độc lập — một
  // lệch hình dạng không được sập panel.
  it('không sập khi genome bên trái mang khoá mà genome bên phải không có', () => {
    const leftWithExtra = { ...baseline, cohesion_bonus: 1.2 } as unknown as KernelGenome;

    expect(() =>
      render(<GenomeCompare left={leftWithExtra} right={baseline} leftLabel="A" rightLabel="B" />),
    ).not.toThrow();
    expect(screen.getByText('cohesion_bonus')).not.toBeNull();
  });

  // Chiều hướng ngược lại: Object.keys(left) một mình sẽ bỏ sót lặng lẽ khoá chỉ có ở bên phải
  // — im lặng còn tệ hơn sập, vì người dùng đọc bảng ra hai genome giống hệt nhau. Union khoá
  // cả hai vế đảm bảo khoá đó vẫn hiện ra.
  it('không bỏ sót lặng lẽ khoá chỉ tồn tại ở genome bên phải', () => {
    const rightWithExtra = { ...baseline, cohesion_bonus: 1.2 } as unknown as KernelGenome;

    render(<GenomeCompare left={baseline} right={rightWithExtra} leftLabel="A" rightLabel="B" />);
    expect(screen.getByText('cohesion_bonus')).not.toBeNull();
  });
});
