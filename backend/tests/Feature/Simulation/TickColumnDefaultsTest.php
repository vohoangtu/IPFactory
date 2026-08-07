<?php

declare(strict_types=1);

namespace Tests\Feature\Simulation;

use App\Modules\Simulation\Actions\ImportWorldAction;
use App\Modules\World\Models\Universe;
use App\Modules\World\Models\World;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

/**
 * `worlds.global_tick` được khai `default(0)` ở `2026_03_03_080456_add_global_tick_to_worlds`
 * và `universes.current_tick` ở `2025_02_26_100002_create_universes_table`, nhưng
 * `2026_03_03_080602_upgrade_time_to_big_integer` gọi `->change()` trên cả hai mà không khai
 * lại default. Từ Laravel 11, `change()` VỨT mọi thuộc tính không được nêu lại, nên trên
 * schema sạch cả hai cột thành NOT NULL không default và mọi đường ghi không nêu chúng sẽ đâm.
 *
 * `CreateGenesisUniverseAction` đã được vá bằng cách khai tường minh hai giá trị đó; ba test
 * dưới canh chính cái default ở tầng schema, là chỗ những đường còn lại (`ImportWorldAction`,
 * factory, seeder) dựa vào.
 */
final class TickColumnDefaultsTest extends TestCase
{
    use RefreshDatabase;

    public function test_a_world_can_be_created_without_naming_global_tick(): void
    {
        $world = World::create([
            'name' => 'Schema Probe',
            'slug' => 'schema-probe',
            'base_genre' => 'fantasy',
            'current_genre' => 'fantasy',
        ]);

        $this->assertSame(0, $world->fresh()->global_tick);
    }

    public function test_import_accepts_a_payload_without_global_tick(): void
    {
        $world = (new ImportWorldAction())->execute([
            'world' => [
                'name' => 'Exported World',
                'slug' => 'exported-world',
                'base_genre' => 'fantasy',
                'current_genre' => 'fantasy',
            ],
            'universes' => [],
        ]);

        $this->assertSame(0, $world->fresh()->global_tick);
    }

    public function test_a_universe_can_be_created_without_naming_current_tick(): void
    {
        $world = World::create([
            'name' => 'Schema Probe',
            'slug' => 'schema-probe',
            'base_genre' => 'fantasy',
            'current_genre' => 'fantasy',
            'global_tick' => 0,
        ]);

        $universe = Universe::create([
            'world_id' => $world->id,
            'name' => 'Probe Universe',
            'status' => 'active',
        ]);

        $this->assertSame(0, $universe->fresh()->current_tick);
    }
}
