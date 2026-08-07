<?php

declare(strict_types=1);

namespace Tests\Feature\Simulation;

use App\Modules\Simulation\Core\Supervisor\SnapshotManager;
use App\Modules\Simulation\Models\UniverseSnapshot;
use App\Modules\World\Models\Universe;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

/**
 * `SnapshotSchemaVersionTest` chứng minh `schema_version` sống sót tới hàng DB. Nó không
 * chứng minh gì về API: `SnapshotResource::toArray()` chưa từng liệt kê khoá này, và
 * `UniverseController::snapshots()` còn tự giới hạn cột select — không có `schema_version`
 * trong đó. Vì FE (`SnapshotPanel.tsx`) mặc định giá trị thiếu về 1, mọi snapshot trộn phiên
 * bản đều trông như cùng version 1, `spansSchemaBoundary` luôn trả false, và cảnh báo ranh
 * giới ở `schemaVersion.ts` — kể cả bản đã được sửa nội dung đúng — không bao giờ hiện lên
 * trong production. Test này canh đúng chỗ hổng đó: hai endpoint GET thật của controller.
 */
final class SnapshotSchemaVersionApiTest extends TestCase
{
    use RefreshDatabase;

    public function test_the_snapshots_list_endpoint_exposes_schema_version(): void
    {
        $universe = Universe::factory()->create();
        UniverseSnapshot::create([
            'universe_id' => $universe->id,
            'tick' => 10,
            'schema_version' => SnapshotManager::SCHEMA_VERSION,
            'state_vector' => [],
            'entropy' => 0.4,
            'stability_index' => 0.8,
            'metrics' => [],
        ]);

        $response = $this->getJson("/api/worldos/universes/{$universe->id}/snapshots");

        $response->assertOk();
        $this->assertSame(
            SnapshotManager::SCHEMA_VERSION,
            $response->json('data.0.schema_version'),
            'GET /universes/{id}/snapshots phải trả schema_version — nếu không FE '
            .'không bao giờ phát hiện được ranh giới ngữ nghĩa trong lịch sử.',
        );
    }

    public function test_the_latest_snapshot_endpoint_exposes_schema_version(): void
    {
        $universe = Universe::factory()->create();
        UniverseSnapshot::create([
            'universe_id' => $universe->id,
            'tick' => 10,
            'schema_version' => SnapshotManager::SCHEMA_VERSION,
            'state_vector' => [],
            'entropy' => 0.4,
            'stability_index' => 0.8,
            'metrics' => [],
        ]);

        $response = $this->getJson("/api/worldos/universes/{$universe->id}/snapshot");

        $response->assertOk();
        $this->assertSame(
            SnapshotManager::SCHEMA_VERSION,
            $response->json('data.schema_version'),
            'GET /universes/{id}/snapshot (số ít, chi tiết mới nhất) cũng phải trả schema_version.',
        );
    }

    /**
     * Hàng ghi trước khi cột `schema_version` tồn tại (hoặc ghi mà không nêu version)
     * giữ default 1 ở tầng cột — API phải đọc đúng giá trị đó, khớp với default mà FE
     * đã giả định (`SnapshotPanel.tsx` dùng `snap.schema_version ?? 1`).
     */
    public function test_a_row_without_an_explicit_version_reads_as_version_one_through_the_api(): void
    {
        $universe = Universe::factory()->create();
        UniverseSnapshot::create([
            'universe_id' => $universe->id,
            'tick' => 11,
            'state_vector' => [],
            'entropy' => 0.4,
            'stability_index' => 0.8,
            'metrics' => [],
        ]);

        $response = $this->getJson("/api/worldos/universes/{$universe->id}/snapshots");

        $response->assertOk();
        $this->assertSame(1, $response->json('data.0.schema_version'));
    }
}
