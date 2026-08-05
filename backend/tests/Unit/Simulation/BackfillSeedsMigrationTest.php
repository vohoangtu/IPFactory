<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Tests\TestCase;

/**
 * The creating hooks only cover rows made from now on. Every world and universe
 * that already exists still has no seed, so it would keep replaying under the
 * colliding world_id + universe_id fallback forever. This migration fills those
 * rows once, and must leave rows that already carry a seed alone.
 */
final class BackfillSeedsMigrationTest extends TestCase
{
    use RefreshDatabase;

    private const MIGRATION = 'database/migrations/2026_08_05_090000_backfill_missing_world_and_universe_seeds.php';

    public function test_it_fills_universes_that_have_no_seed(): void
    {
        $worldId = $this->insertWorld(['world_seed' => json_encode(['seed' => 1])]);
        $id = $this->insertUniverse($worldId, 0);

        $this->runMigration();

        $seed = (int) DB::table('universes')->where('id', $id)->value('seed');
        $this->assertNotSame(0, $seed, 'a universe left at the column default must be backfilled');
    }

    public function test_it_gives_two_seedless_universes_different_seeds(): void
    {
        $worldId = $this->insertWorld(['world_seed' => json_encode(['seed' => 1])]);
        $a = $this->insertUniverse($worldId, 0);
        $b = $this->insertUniverse($worldId, 0);

        $this->runMigration();

        $this->assertNotSame(
            (int) DB::table('universes')->where('id', $a)->value('seed'),
            (int) DB::table('universes')->where('id', $b)->value('seed'),
            'backfilling every row with one shared value would keep them on a shared trajectory'
        );
    }

    public function test_it_does_not_touch_a_universe_that_already_has_a_seed(): void
    {
        $worldId = $this->insertWorld(['world_seed' => json_encode(['seed' => 1])]);
        $id = $this->insertUniverse($worldId, 4242);

        $this->runMigration();

        $this->assertSame(4242, (int) DB::table('universes')->where('id', $id)->value('seed'));
    }

    public function test_it_adds_a_seed_key_to_worlds_without_one_and_keeps_the_rest(): void
    {
        $id = $this->insertWorld(['world_seed' => json_encode(['inspiration_pool' => 5])]);

        $this->runMigration();

        $seed = json_decode((string) DB::table('worlds')->where('id', $id)->value('world_seed'), true);
        $this->assertIsInt($seed['seed'] ?? null);
        $this->assertNotSame(0, $seed['seed']);
        $this->assertSame(5, $seed['inspiration_pool'], 'other world_seed keys must survive the backfill');
    }

    public function test_it_handles_a_null_world_seed(): void
    {
        $id = $this->insertWorld(['world_seed' => null]);

        $this->runMigration();

        $seed = json_decode((string) DB::table('worlds')->where('id', $id)->value('world_seed'), true);
        $this->assertIsInt($seed['seed'] ?? null);
    }

    public function test_it_does_not_touch_a_world_that_already_has_a_seed(): void
    {
        $id = $this->insertWorld(['world_seed' => json_encode(['seed' => 999])]);

        $this->runMigration();

        $seed = json_decode((string) DB::table('worlds')->where('id', $id)->value('world_seed'), true);
        $this->assertSame(999, $seed['seed']);
    }

    private function runMigration(): void
    {
        (require base_path(self::MIGRATION))->up();
    }

    /**
     * Rows are inserted through the query builder on purpose: going through the
     * Eloquent models would fire the creating hooks and there would be nothing
     * left to backfill.
     */
    private function insertWorld(array $attributes): int
    {
        DB::table('ruleset_definitions')->insertOrIgnore([
            'id' => 'realistic_modern',
            'name' => 'Realistic Modern (test stub)',
            'created_at' => now(),
            'updated_at' => now(),
        ]);

        return (int) DB::table('worlds')->insertGetId(array_merge([
            'name' => 'legacy world',
            'slug' => 'legacy-world-'.uniqid(),
            'global_tick' => 0,
            'created_at' => now(),
            'updated_at' => now(),
        ], $attributes));
    }

    private function insertUniverse(int $worldId, int $seed): int
    {
        return (int) DB::table('universes')->insertGetId([
            'world_id' => $worldId,
            'name' => 'legacy universe',
            'current_tick' => 0,
            'seed' => $seed,
            'created_at' => now(),
            'updated_at' => now(),
        ]);
    }
}
