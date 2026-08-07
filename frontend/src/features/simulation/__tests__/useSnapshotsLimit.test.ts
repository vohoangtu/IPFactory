import { describe, it, expect } from 'vitest';
import { simulationQueries } from '../api/queries';
import { qk } from '@/shared/config/queryKeys';

describe('simulationQueries.snapshots', () => {
  it('mặc định giữ nguyên limit 50 để chỗ gọi cũ không đổi hành vi', () => {
    const opts = simulationQueries.snapshots(7);
    expect(opts.queryKey).toEqual([...qk.snapshots(7), 50]);
  });

  it('limit khác cho ra queryKey khác, để hai consumer không ghi đè cache của nhau', () => {
    const short = simulationQueries.snapshots(7, 15_000, 50);
    const long = simulationQueries.snapshots(7, 15_000, 150);
    expect(short.queryKey).not.toEqual(long.queryKey);
  });

  it('queryKey vẫn bắt đầu bằng prefix qk.snapshots, để invalidateQueries còn khớp', () => {
    const opts = simulationQueries.snapshots(7, 15_000, 150);
    const prefix = qk.snapshots(7);
    expect((opts.queryKey as unknown[]).slice(0, prefix.length)).toEqual([...prefix]);
  });
});
