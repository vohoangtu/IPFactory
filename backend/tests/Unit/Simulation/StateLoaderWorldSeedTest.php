<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Contracts\UniverseSimilarityServiceInterface;
use App\Modules\Institutions\Contracts\InstitutionalRepositoryInterface;
use App\Modules\Intelligence\Contracts\ActorRepositoryInterface;
use App\Modules\Intelligence\Services\EcosystemMetricsService;
use App\Modules\Narrative\Services\OmenIntegrationService;
use App\Modules\Simulation\Core\Runtime\State\StateLoader;
use App\Modules\World\Models\Universe;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Mockery;
use Tests\TestCase;

/**
 * StateLoader is the single place a WorldState is built for a tick, and it is
 * where the kernel-facing view of the universe row is assembled (see the
 * tech_level sync it already does). The rules-DSL path reads its seed off that
 * state — without this the seed would have to be re-fetched from the DB on
 * every tick, or (as before) never arrive at all.
 */
final class StateLoaderWorldSeedTest extends TestCase
{
    use RefreshDatabase;

    protected function tearDown(): void
    {
        Mockery::close();
        parent::tearDown();
    }

    public function test_load_puts_the_universe_seed_into_the_state(): void
    {
        $universe = $this->makeUniverse(seed: 98765);

        $state = $this->makeLoader()->load($universe);

        $this->assertSame(
            98765,
            $state->get('world_seed'),
            'StateLoader must expose universes.seed as world_seed on the WorldState'
        );
    }

    public function test_load_defaults_world_seed_to_zero_when_the_universe_has_none(): void
    {
        $universe = $this->makeUniverse(seed: null);

        $state = $this->makeLoader()->load($universe);

        $this->assertSame(
            0,
            $state->get('world_seed'),
            'a universe with no seed must yield 0, not null — the engine field is uint64'
        );
    }

    public function test_load_prefers_the_universe_row_over_a_stale_state_vector_copy(): void
    {
        // StateWriter persists the whole WorldState back into state_vector, so
        // an older world_seed can be sitting in there. The universe row is the
        // source of truth.
        $universe = $this->makeUniverse(seed: 555, stateVector: ['world_seed' => 111]);

        $state = $this->makeLoader()->load($universe);

        $this->assertSame(555, $state->get('world_seed'));
    }

    private function makeUniverse(?int $seed, array $stateVector = []): Universe
    {
        $universe = Mockery::mock(Universe::class)->makePartial();
        $universe->id = 1;
        $universe->state_vector = $stateVector;
        $universe->level = 1;
        $universe->observation_load = 0.0;
        $universe->last_observed_at = null;
        $universe->seed = $seed;

        return $universe;
    }

    private function makeLoader(): StateLoader
    {
        $actorRepo = Mockery::mock(ActorRepositoryInterface::class);
        $actorRepo->shouldReceive('findActiveByUniverse')->andReturn([]);

        $instRepo = Mockery::mock(InstitutionalRepositoryInterface::class);
        $instRepo->shouldReceive('findActiveByUniverse')->andReturn([]);

        $ecosystemMetrics = Mockery::mock(EcosystemMetricsService::class);
        $ecosystemMetrics->shouldReceive('forUniverse')->andReturn([]);

        $omenService = Mockery::mock(OmenIntegrationService::class);
        $omenService->shouldReceive('getCurrentOmen')->andReturn([
            'type' => 'calm',
            'sci_modifier' => 1.0,
            'entropy_modifier' => 1.0,
            'description' => 'Test omen',
        ]);

        return new StateLoader(
            $actorRepo,
            $instRepo,
            $ecosystemMetrics,
            $omenService,
            Mockery::mock(UniverseSimilarityServiceInterface::class),
        );
    }
}
