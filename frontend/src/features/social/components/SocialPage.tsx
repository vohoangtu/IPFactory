'use client';

import { UniverseSelect } from '@/features/ops-shell';
import { useSimStore } from '@/shared/store/simStore';
import { SocialBoard } from './SocialBoard';

export function SocialPage() {
  const universeId = useSimStore((s) => s.selectedUniverseId);
  return (
    <div className="mx-auto flex max-w-5xl flex-col gap-4">
      <div className="flex items-center justify-between gap-4">
        <h1 className="font-mono text-xs uppercase tracking-[0.3em] text-[var(--color-text-muted)]">Xã hội</h1>
        <UniverseSelect />
      </div>
      <SocialBoard universeId={universeId} />
    </div>
  );
}
