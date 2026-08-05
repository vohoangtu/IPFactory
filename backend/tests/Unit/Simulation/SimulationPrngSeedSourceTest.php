<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\World\Models\Universe;
use App\Modules\World\Models\World;
use App\Support\Simulation\SimulationPRNG;
use Tests\TestCase;

/**
 * SimulationPRNG is the PHP-side counterpart of the Rust kernel RNG: nine call
 * sites draw from it (anomalies, omens, chaos, transmigration, cheat grants,
 * kernel mutation, narrative compilation, civilisation discovery).
 *
 * It read worlds.world_seed['entropy_hash'] — a key nothing in the repository
 * has ever written — so it always fell through to crc32(world_id . universe_id)
 * and ignored the recorded seed entirely. Two universes could not be told apart
 * by their seeds, and re-creating a universe with the same ids replayed the same
 * draws regardless of seed.
 *
 * Precedence is universes.seed > worlds.world_seed['seed'] > the legacy
 * 'entropy_hash' key > the old crc32 fallback.
 */
final class SimulationPrngSeedSourceTest extends TestCase
{
    public function test_it_seeds_from_the_universe_seed(): void
    {
        $universe = $this->makeUniverse(seed: 4242, tick: 7, worldSeed: ['seed' => 111]);

        $this->assertSame(
            (new SimulationPRNG(4242 + 7))->nextFloat(),
            SimulationPRNG::forUniverse($universe)->nextFloat(),
            'universes.seed is the recorded per-universe seed and must win'
        );
    }

    public function test_two_universes_with_different_seeds_draw_differently(): void
    {
        $a = $this->makeUniverse(seed: 4242, tick: 7);
        $b = $this->makeUniverse(seed: 9999, tick: 7);

        $this->assertNotSame(
            SimulationPRNG::forUniverse($a)->nextFloat(),
            SimulationPRNG::forUniverse($b)->nextFloat()
        );
    }

    public function test_it_falls_back_to_the_world_seed_when_the_universe_has_none(): void
    {
        $universe = $this->makeUniverse(seed: 0, tick: 3, worldSeed: ['seed' => 555]);

        $this->assertSame(
            (new SimulationPRNG(555 + 3))->nextFloat(),
            SimulationPRNG::forUniverse($universe)->nextFloat()
        );
    }

    public function test_it_still_honours_the_legacy_entropy_hash_key(): void
    {
        $universe = $this->makeUniverse(seed: 0, tick: 3, worldSeed: ['entropy_hash' => 'abc']);

        $this->assertSame(
            (new SimulationPRNG(crc32('abc') + 3))->nextFloat(),
            SimulationPRNG::forUniverse($universe)->nextFloat(),
            'data written under the old key must keep its trajectory'
        );
    }

    public function test_it_falls_back_to_the_id_hash_when_nothing_is_seeded(): void
    {
        $universe = $this->makeUniverse(seed: 0, tick: 3, worldSeed: []);

        $this->assertSame(
            (new SimulationPRNG(crc32('9'.'42') + 3))->nextFloat(),
            SimulationPRNG::forUniverse($universe)->nextFloat(),
            'the pre-existing fallback must be unchanged for unseeded data'
        );
    }

    public function test_it_survives_a_universe_with_no_world_loaded(): void
    {
        $universe = new Universe();
        $universe->id = 42;
        $universe->world_id = 9;
        $universe->current_tick = 3;
        $universe->seed = 4242;
        $universe->setRelation('world', null);

        $this->assertSame(
            (new SimulationPRNG(4242 + 3))->nextFloat(),
            SimulationPRNG::forUniverse($universe)->nextFloat()
        );
    }

    public function test_the_same_universe_at_the_same_tick_replays_identically(): void
    {
        $universe = $this->makeUniverse(seed: 4242, tick: 7);

        $first = SimulationPRNG::forUniverse($universe);
        $second = SimulationPRNG::forUniverse($universe);

        $this->assertSame(
            [$first->nextFloat(), $first->nextFloat(), $first->nextFloat()],
            [$second->nextFloat(), $second->nextFloat(), $second->nextFloat()]
        );
    }

    private function makeUniverse(int $seed, int $tick, ?array $worldSeed = null): Universe
    {
        $world = new World();
        $world->id = 9;
        $world->world_seed = $worldSeed;

        $universe = new Universe();
        $universe->id = 42;
        $universe->world_id = 9;
        $universe->current_tick = $tick;
        $universe->seed = $seed;
        $universe->setRelation('world', $world);

        return $universe;
    }
}
