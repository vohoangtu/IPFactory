<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Services\Core\CausalCacheService;
use Tests\TestCase;

/**
 * The rule-VM result cache keys on tick + entropy + field_resonance + DSL only.
 * Two different universes that happen to sit at the same tick and entropy shared
 * a cache entry — so the world_seed threaded into evaluateRules() would have no
 * observable effect whenever the cache hit, and universe A's rule outputs would
 * be applied to universe B.
 */
final class CausalCacheKeyTest extends TestCase
{
    private const DSL = 'rule r { when true then event "x" }';

    public function test_cache_key_separates_universes(): void
    {
        $service = new CausalCacheService();

        $a = $service->getCacheKey(['tick' => 7, 'entropy' => 0.5, 'universe_id' => 1, 'world_seed' => 111], self::DSL);
        $b = $service->getCacheKey(['tick' => 7, 'entropy' => 0.5, 'universe_id' => 2, 'world_seed' => 222], self::DSL);

        $this->assertNotSame($a, $b, 'two universes at the same tick/entropy must not share a rule-evaluation cache entry');
    }

    public function test_cache_key_separates_seeds_within_one_universe(): void
    {
        $service = new CausalCacheService();

        $a = $service->getCacheKey(['tick' => 7, 'entropy' => 0.5, 'universe_id' => 1, 'world_seed' => 111], self::DSL);
        $b = $service->getCacheKey(['tick' => 7, 'entropy' => 0.5, 'universe_id' => 1, 'world_seed' => 999], self::DSL);

        $this->assertNotSame($a, $b, 'a re-seeded universe must not read the previous seed’s cached outputs');
    }

    public function test_cache_key_is_stable_for_the_same_state(): void
    {
        $service = new CausalCacheService();
        $state = ['tick' => 7, 'entropy' => 0.5, 'universe_id' => 1, 'world_seed' => 111];

        $this->assertSame(
            $service->getCacheKey($state, self::DSL),
            $service->getCacheKey($state, self::DSL),
            'the cache must still hit for an identical state — this is a correctness fix, not a cache-buster'
        );
    }
}
