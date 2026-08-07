import { queryOptions } from '@tanstack/react-query';
import { apiClient } from '@/shared/lib/apiClient';
import { takeData } from '@/shared/lib/unwrap';
import { qk } from '@/shared/config/queryKeys';
import type { Snapshot, BranchSummary, GenomeComparison } from '@/shared/types/api';

/**
 * Default polling interval (15s) when WebSocket is not connected.
 * When WebSocket is active, pass `false` to disable polling.
 */
const DEFAULT_POLL_MS = 15_000;

export const simulationQueries = {
  /**
   * Snapshots for a universe.
   *
   * `limit` nằm SAU prefix `qk.snapshots(id)` chứ không đổi chính hàm key: chỗ
   * `invalidateQueries({ queryKey: qk.snapshots(id) })` ở hooks/index.ts dựa vào việc React
   * Query khớp theo prefix, nên đổi hàm key sẽ âm thầm làm hỏng invalidate sau khi tạo snapshot.
   */
  snapshots: (
    universeId: number,
    refetchInterval: number | false = DEFAULT_POLL_MS,
    limit = 50,
  ) =>
    queryOptions({
      queryKey: [...qk.snapshots(universeId), limit],
      queryFn: async (): Promise<Snapshot[]> => {
        const data = takeData<Snapshot[] | undefined>(
          (await apiClient.get(`/worldos/universes/${universeId}/snapshots`, { params: { limit } })).data,
        );
        return Array.isArray(data) ? data : [];
      },
      staleTime: 10_000,
      refetchInterval,
      enabled: universeId > 0,
    }),

  /** Forks / branches for a universe */
  forks: (universeId: number, refetchInterval: number | false = DEFAULT_POLL_MS) =>
    queryOptions({
      queryKey: qk.forks(universeId),
      queryFn: async (): Promise<BranchSummary[]> => {
        const data = takeData<BranchSummary[] | undefined>(
          (await apiClient.get(`/worldos/universes/${universeId}/forks`)).data,
        );
        return Array.isArray(data) ? data : [];
      },
      staleTime: 10_000,
      refetchInterval,
      enabled: universeId > 0,
    }),

  /**
   * Genome của một universe, so với genome mặc định đã hiệu chuẩn (`against` bỏ trống)
   * hoặc với genome của một universe khác.
   *
   * Genome chỉ đổi khi fork/mutate, không đổi theo tick, nên không poll.
   */
  genomeComparison: (universeId: number, against: number | null = null) =>
    queryOptions({
      queryKey: qk.genomeComparison(universeId, against),
      queryFn: async (): Promise<GenomeComparison> =>
        takeData<GenomeComparison>(
          (
            await apiClient.get(`/apex/universes/${universeId}/genome-comparison`, {
              params: against ? { against } : undefined,
            })
          ).data,
        ),
      staleTime: 60_000,
      enabled: universeId > 0,
    }),
};
