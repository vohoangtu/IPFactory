import { beforeEach, describe, expect, it, vi } from 'vitest';
import { render, renderHook, screen, waitFor } from '@testing-library/react';
import type { ReactNode } from 'react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';

const mockGet = vi.hoisted(() => vi.fn());

vi.mock('@/shared/lib/apiClient', () => ({
  TOKEN_KEY: 'worldos_token',
  apiClient: { get: mockGet, post: vi.fn(), delete: vi.fn() },
}));

vi.mock('@/features/universe-workspace', () => ({
  useUniverses: () => ({ data: [{ id: 1, name: 'Alpha' }, { id: 2, name: 'Beta' }] }),
}));

import { useGenomeComparison } from '@/features/simulation';
import GenomePanel from '../components/GenomePanel';

const genome = {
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

const payload = {
  data: {
    left: genome,
    right: { ...genome, entropy_sink_rate: 0.0307 },
    left_label: 'Alpha',
    right_label: 'Mặc định đã hiệu chuẩn',
  },
};

const wrapper = ({ children }: { children: ReactNode }) => {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false, gcTime: 0 } } });
  return <QueryClientProvider client={qc}>{children}</QueryClientProvider>;
};

describe('useGenomeComparison', () => {
  beforeEach(() => mockGet.mockReset());

  it('gọi đúng endpoint genome-comparison, không kèm `against` khi so với mặc định', async () => {
    mockGet.mockResolvedValueOnce(payload);
    const { result } = renderHook(() => useGenomeComparison(1), { wrapper });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    expect(mockGet).toHaveBeenCalledWith('/apex/universes/1/genome-comparison', {
      params: undefined,
    });
  });

  it('truyền `against` khi so với một universe khác', async () => {
    mockGet.mockResolvedValueOnce(payload);
    const { result } = renderHook(() => useGenomeComparison(1, 2), { wrapper });
    await waitFor(() => expect(result.current.comparison).not.toBeNull());
    expect(mockGet).toHaveBeenCalledWith('/apex/universes/1/genome-comparison', {
      params: { against: 2 },
    });
  });

  it('universeId null → không gọi API', () => {
    renderHook(() => useGenomeComparison(null), { wrapper });
    expect(mockGet).not.toHaveBeenCalled();
  });
});

// Trước fix này, GenomeCompare được export nhưng không trang nào render và không hook
// nào gọi endpoint — tiêu chí nghiệm thu "UI so hai genome cạnh nhau" chỉ đúng ở mức
// component. Test dưới đây đi qua CẢ chuỗi: panel → hook → apiClient → GenomeCompare.
describe('GenomePanel', () => {
  beforeEach(() => mockGet.mockReset());

  it('render bảng so genome từ dữ liệu endpoint trả về', async () => {
    mockGet.mockResolvedValueOnce(payload);
    render(<GenomePanel universeId={1} />, { wrapper });

    await waitFor(() => expect(screen.queryByText('entropy_sink_rate')).not.toBeNull());
    expect(mockGet).toHaveBeenCalledWith('/apex/universes/1/genome-comparison', {
      params: undefined,
    });

    // Cả mười chiều có mặt, và chiều lệch được đánh dấu.
    for (const key of Object.keys(genome)) {
      expect(screen.getByText(key)).not.toBeNull();
    }
    expect(screen.getAllByTestId('genome-row-changed')).toHaveLength(1);

    // Nhãn hai cột đến từ backend, không phải chuỗi cứng trong panel. Tra theo
    // columnheader chứ không theo text: chuỗi "Mặc định đã hiệu chuẩn" cũng là nhãn của
    // một <option> trong dropdown, nên tra theo text sẽ trúng hai chỗ và không chứng minh
    // được cột tiêu đề lấy nhãn từ phản hồi.
    expect(screen.getByRole('columnheader', { name: 'Alpha' })).not.toBeNull();
    expect(
      screen.getByRole('columnheader', { name: 'Mặc định đã hiệu chuẩn' }),
    ).not.toBeNull();
  });

  // Điều kiện nghiệm thu là "UI so hai genome cạnh nhau", nên phải có một BỀ MẶT thật
  // render nó. Test trên render GenomePanel trực tiếp, tức nó vẫn xanh nếu ai đó gỡ panel
  // khỏi SimulationOps. Test này đóng đúng khe hở đó.
  it('SimulationOps render GenomePanel trong lưới của nó', async () => {
    mockGet.mockResolvedValue(payload);
    const { SimulationOps } = await import('@/features/simulation');
    render(<SimulationOps universeId={1} />, { wrapper });

    await waitFor(() => expect(screen.queryByText('Kernel Genome')).not.toBeNull());
    await waitFor(() =>
      expect(screen.queryByText('entropy_order_coupling')).not.toBeNull(),
    );
  });
});
