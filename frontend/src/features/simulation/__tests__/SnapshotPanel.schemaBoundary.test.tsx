import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';

const snapshots = vi.hoisted(() => ({ current: [] as Array<Record<string, unknown>> }));

vi.mock('../hooks', () => ({
  useSnapshots: () => ({ snapshots: snapshots.current, isLoading: false }),
  useCreateSnapshot: () => ({ mutate: vi.fn(), isPending: false }),
}));

import SnapshotPanel from '../components/SnapshotPanel';

function snap(id: number, tick: number, schema_version: number) {
  return {
    id,
    universe_id: 1,
    tick,
    schema_version,
    label: `snap ${id}`,
    created_at: null,
    summary: '',
    note: '',
    entropy: 0.5,
    stability_index: 0.5,
    metrics: {},
  };
}

describe('SnapshotPanel — cảnh báo ranh giới schema', () => {
  it('cảnh báo khi danh sách trộn snapshot trước và sau P3', () => {
    snapshots.current = [snap(1, 10, 1), snap(2, 20, 2)];
    render(<SnapshotPanel universeId={1} />);
    expect(screen.getByRole('status').textContent).toContain('civ_fields');
  });

  it('không cảnh báo khi mọi snapshot cùng phiên bản', () => {
    snapshots.current = [snap(1, 10, 2), snap(2, 20, 2)];
    render(<SnapshotPanel universeId={1} />);
    expect(screen.queryByRole('status')).toBeNull();
  });

  it('snapshot cũ thiếu hẳn schema_version được coi là phiên bản 1', () => {
    const legacy = snap(1, 10, 2) as Record<string, unknown>;
    delete legacy.schema_version;
    snapshots.current = [legacy, snap(2, 20, 2)];
    render(<SnapshotPanel universeId={1} />);
    expect(screen.queryByRole('status')).not.toBeNull();
  });
});
