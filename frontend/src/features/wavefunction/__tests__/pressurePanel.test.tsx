import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { PressurePanel } from '@/features/wavefunction';

// Dự án không cài jest-dom, nên dùng matcher thuần (queryBy… / textContent)
// thay cho toBeInTheDocument() mà plan viết.
describe('PressurePanel', () => {
  it('hiển thị cả năm trường áp lực', () => {
    render(
      <PressurePanel
        pressures={{
          war: 0.42,
          economic: 0.31,
          religious: 0.18,
          migration: 0.55,
          innovation: 0.27,
        }}
      />,
    );

    for (const label of [/war/i, /economic/i, /religious/i, /migration/i, /innovation/i]) {
      expect(screen.queryByText(label)).not.toBeNull();
    }
  });

  it('hiển thị giá trị dạng phần trăm', () => {
    render(<PressurePanel pressures={{ war: 0.42 }} />);
    expect(screen.queryByText('42%')).not.toBeNull();
  });

  it('báo trạng thái tĩnh lặng khi mọi áp lực bằng 0', () => {
    render(
      <PressurePanel
        pressures={{ war: 0, economic: 0, religious: 0, migration: 0, innovation: 0 }}
      />,
    );
    expect(screen.queryByText(/không có áp lực/i)).not.toBeNull();
  });

  it('không vỡ khi thiếu dữ liệu', () => {
    render(<PressurePanel pressures={{}} />);
    expect(screen.queryByText(/không có áp lực/i)).not.toBeNull();
  });
});
