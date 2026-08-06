<?php

declare(strict_types=1);

namespace Tests\Feature\Simulation;

use App\Modules\Simulation\Core\Supervisor\SnapshotManager;
use App\Modules\Simulation\Repositories\UniverseSnapshotRepository;
use App\Modules\World\Models\Universe;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Schema;
use Tests\TestCase;

final class SnapshotSchemaVersionTest extends TestCase
{
    use RefreshDatabase;

    public function test_column_exists_with_default_one(): void
    {
        $this->assertTrue(
            Schema::hasColumn('universe_snapshots', 'schema_version'),
            'thiếu cột schema_version',
        );
    }

    public function test_current_schema_version_is_three(): void
    {
        $this->assertSame(
            3,
            SnapshotManager::SCHEMA_VERSION,
            'P2 đổi ngữ nghĩa entropy nên version phải là 3',
        );
    }

    public function test_schema_version_three_marks_the_entropy_semantics_change(): void
    {
        $this->assertSame(
            3,
            SnapshotManager::SCHEMA_VERSION,
            'P2 đổi ngữ nghĩa entropy (trần 1.0 → cân bằng drift/lambda); '
            .'snapshot mới phải phân biệt được với snapshot cũ'
        );
    }

    /**
     * Hằng số và cột tồn tại chưa chứng minh gì: giá trị phải thực sự đi tới
     * hàng dữ liệu. UniverseSnapshotRepository::save() dựng mảng thuộc tính riêng
     * với danh sách khoá cố định, nên một khoá mới do SnapshotManager truyền vào
     * bị bỏ im lặng và snapshot mới vẫn nằm ở default 1 mãi mãi — FE sẽ không bao
     * giờ cảnh báo được ranh giới.
     */
    public function test_a_saved_snapshot_carries_the_current_schema_version(): void
    {
        $universe = Universe::factory()->create();

        $saved = app(UniverseSnapshotRepository::class)->save($universe, [
            'tick' => 5,
            'schema_version' => SnapshotManager::SCHEMA_VERSION,
            'state_vector' => ['zones' => []],
            'entropy' => 0.4,
            'stability_index' => 0.8,
            'metrics' => [],
        ]);

        $this->assertSame(
            SnapshotManager::SCHEMA_VERSION,
            (int) $saved->fresh()->schema_version,
            'schema_version bị rơi trên đường xuống DB',
        );
    }

    /**
     * Hàng cũ (ghi trước P3) phải giữ version 1 — đó là cả mục đích của cột này.
     */
    public function test_a_snapshot_saved_without_a_version_defaults_to_one(): void
    {
        $universe = Universe::factory()->create();

        $saved = app(UniverseSnapshotRepository::class)->save($universe, [
            'tick' => 6,
            'state_vector' => [],
            'entropy' => 0.4,
            'stability_index' => 0.8,
            'metrics' => [],
        ]);

        $this->assertSame(1, (int) $saved->fresh()->schema_version);
    }
}
