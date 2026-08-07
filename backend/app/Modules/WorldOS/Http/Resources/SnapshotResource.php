<?php

namespace App\Modules\WorldOS\Http\Resources;

use Illuminate\Http\Request;
use Illuminate\Http\Resources\Json\JsonResource;

class SnapshotResource extends JsonResource
{
    public function toArray(Request $request): array
    {
        return [
            'id' => $this->id,
            'universe_id' => (int) $this->universe_id,
            'tick' => (int) $this->tick,
            // Hàng ghi trước khi cột này tồn tại (hoặc ghi mà không nêu version) đọc là 1,
            // khớp default ở tầng cột (migration `add_schema_version_to_universe_snapshots`)
            // và giả định `?? 1` ở FE (`SnapshotPanel.tsx`). Thiếu dòng này, FE luôn thấy
            // mọi snapshot cùng version 1 và cảnh báo ranh giới ngữ nghĩa không bao giờ hiện.
            'schema_version' => (int) ($this->schema_version ?? 1),
            'label' => "Snapshot {$this->tick}",
            'created_at' => optional($this->created_at)->toISOString(),
            'summary' => $this->getSummary(),
            'note' => $this->getSummary(),
            'entropy' => (float) ($this->entropy ?? 0),
            'stability_index' => (float) ($this->stability_index ?? 0),
            'metrics' => $this->metrics ?? [],
        ];
    }
}
