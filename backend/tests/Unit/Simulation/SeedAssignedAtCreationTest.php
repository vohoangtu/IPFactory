<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\World\Models\Universe;
use App\Modules\World\Models\World;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

/**
 * Until now the only code that ever assigned a seed was UniverseForkAction.
 * Every other creation path (CreateGenesisUniverseAction, CreateUniverseStep,
 * UniverseRepository, ArenaRunCommand, MultiverseSynthesisService, ImportWorld)
 * left universes.seed at its column default of 0 and worlds.world_seed without
 * a 'seed' key — so the seed plumbing built in P0 carried a uniform zero, and
 * the zone kernel fell back to world_id + universe_id.
 *
 * The assignment lives on the model's creating hook rather than in each action:
 * it is an invariant of the row ("a universe always has a recorded seed"), and
 * there are six creation sites plus factories.
 */
final class SeedAssignedAtCreationTest extends TestCase
{
    use RefreshDatabase;

    public function test_a_new_universe_gets_a_nonzero_seed(): void
    {
        $universe = Universe::factory()->create();

        $this->assertNotSame(0, (int) $universe->seed, 'a universe created without an explicit seed must be assigned one');
        $this->assertSame((int) $universe->seed, (int) $universe->fresh()->seed, 'the assigned seed must be the value persisted');
    }

    public function test_two_universes_do_not_share_a_seed(): void
    {
        $a = Universe::factory()->create();
        $b = Universe::factory()->create();

        $this->assertNotSame((int) $a->seed, (int) $b->seed);
    }

    public function test_an_explicitly_assigned_seed_is_never_overwritten(): void
    {
        // This is the UniverseForkAction path: it picks the child's seed itself.
        $universe = new Universe();
        $universe->world_id = World::factory()->create()->id;
        $universe->name = 'forked';
        $universe->current_tick = 0;
        $universe->seed = 4242;
        $universe->save();

        $this->assertSame(4242, (int) $universe->fresh()->seed);
    }

    public function test_a_mass_assigned_seed_survives(): void
    {
        // ImportWorldAction re-creates universes from an export payload with
        // Universe::create(); if `seed` is not fillable the imported seed is
        // silently dropped and the import replays a different world.
        // Deliberately NOT via the factory: Factory::make() runs inside
        // Model::unguarded(), so a factory-based assertion here would pass
        // whether or not `seed` is fillable.
        $universe = Universe::create([
            'world_id' => World::factory()->create()->id,
            'name' => 'imported',
            'current_tick' => 0,
            'seed' => 777,
        ]);

        $this->assertSame(777, (int) $universe->fresh()->seed);
    }

    public function test_a_new_world_gets_a_seed_key_without_losing_the_rest_of_world_seed(): void
    {
        $world = World::factory()->create();

        $seed = $world->fresh()->world_seed;
        $this->assertIsArray($seed);
        $this->assertArrayHasKey('seed', $seed, 'worlds.world_seed must carry a seed — WorldConfig::seed_u64() reads that key first');
        $this->assertIsInt($seed['seed']);
        $this->assertNotSame(0, $seed['seed']);
        $this->assertSame(123, $seed['test'] ?? null, 'existing world_seed keys (inspiration_pool, …) must be preserved');
    }

    public function test_an_explicit_world_seed_is_never_overwritten(): void
    {
        $world = World::factory()->create(['world_seed' => ['seed' => 999, 'inspiration_pool' => 3]]);

        $this->assertSame(
            ['seed' => 999, 'inspiration_pool' => 3],
            $world->fresh()->world_seed
        );
    }
}
