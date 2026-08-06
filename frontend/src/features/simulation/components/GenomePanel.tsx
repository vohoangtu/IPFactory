'use client';

import { useState } from 'react';
import { Dna, RefreshCcw } from 'lucide-react';

import SectionPanel from '@/shared/ui/SectionPanel';
import EmptyState from '@/shared/ui/EmptyState';
import { useUniverses } from '@/features/universe-workspace';
import { useGenomeComparison } from '../hooks';
import { GenomeCompare } from './GenomeCompare';

/**
 * Bề mặt thật của `GenomeCompare`.
 *
 * Trước đây component so genome được export từ `features/simulation` nhưng không trang
 * nào render, và không hook nào gọi `universes/{id}/genome-comparison` — nghĩa là điều
 * kiện nghiệm thu "UI so hai genome cạnh nhau" chỉ đúng ở mức component, không đúng ở
 * mức sản phẩm. Panel này đặt nó vào lưới `SimulationOps`, cạnh Branches & Forks, vì đó
 * là chỗ người dùng đã fork/mutate và cần biết genome đã trôi đi đâu.
 *
 * Mặc định so với genome mặc định ĐÃ HIỆU CHUẨN (P2) — câu hỏi thường gặp nhất là "vũ trụ
 * này lệch bao nhiêu so với chuẩn". Chọn một universe khác trong dropdown thì backend so
 * hai vũ trụ với nhau (tham số `against`).
 */
export default function GenomePanel({ universeId }: { universeId: number }) {
  const [against, setAgainst] = useState<number | null>(null);
  const { data: universes = [] } = useUniverses();
  const { comparison, isLoading } = useGenomeComparison(universeId, against);

  const others = universes.filter((u) => u.id !== universeId);

  return (
    <SectionPanel>
      <div className="mb-6 flex items-center gap-3">
        <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-500/10">
          <Dna size={18} className="text-emerald-400" />
        </div>
        <div className="flex-1">
          <h3 className="text-base font-black tracking-tight text-white">Kernel Genome</h3>
          <p className="text-xs text-slate-500">Mười chiều tham số vận hành của vũ trụ</p>
        </div>
      </div>

      <div className="mb-4">
        <label
          htmlFor="genome-compare-against"
          className="mb-1 block text-[11px] text-slate-500"
        >
          So với
        </label>
        <select
          id="genome-compare-against"
          value={against ?? ''}
          onChange={(e) => setAgainst(e.target.value ? Number(e.target.value) : null)}
          className="w-full rounded-lg border border-slate-800 bg-slate-900/60 px-3 py-2 text-xs text-white outline-none transition-colors focus:border-cyan-500/40"
        >
          <option value="">Mặc định đã hiệu chuẩn</option>
          {others.map((u) => (
            <option key={u.id} value={u.id}>
              {u.name || `Universe ${u.id}`}
            </option>
          ))}
        </select>
      </div>

      {isLoading && !comparison ? (
        <div className="flex items-center justify-center py-12">
          <RefreshCcw size={20} className="animate-spin text-slate-600" />
        </div>
      ) : !comparison ? (
        <EmptyState
          icon={Dna}
          title="Không có genome"
          message="Vũ trụ này chưa có kernel_genome để so sánh."
        />
      ) : (
        <GenomeCompare
          left={comparison.left}
          right={comparison.right}
          leftLabel={comparison.left_label}
          rightLabel={comparison.right_label}
        />
      )}
    </SectionPanel>
  );
}
