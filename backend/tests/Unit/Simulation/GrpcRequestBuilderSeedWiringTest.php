<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Services\Core\Grpc\GrpcRequestBuilder;
use Tests\TestCase;

/**
 * P0 findings M1 + M4: GrpcRequestBuilder must thread world_config['world_seed'] onto
 * the protobuf WorldConfig.world_seed_json field on every path that can advance a
 * universe (single advance AND each item of a batch advance) — otherwise
 * worldos-core::WorldConfig::seed_u64() never sees the real seed and silently falls
 * back to world_id + universe_id (collisions, no reproducibility).
 */
final class GrpcRequestBuilderSeedWiringTest extends TestCase
{
    public function test_build_advance_request_sets_world_seed_json(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildAdvanceRequest(
            universeId: 1,
            ticks: 10,
            stateInput: [],
            worldConfig: [
                'world_id' => 3,
                'origin' => 'generic',
                'axioms' => [],
                'world_seed' => ['seed' => 12345],
            ],
        );

        $config = $request->getWorldConfig();
        $this->assertNotNull($config, 'buildAdvanceRequest() must set world_config when one is given');
        $this->assertSame(
            ['seed' => 12345],
            json_decode($config->getWorldSeedJson(), true),
            'world_config.world_seed_json must carry the real world_seed — M1 regression'
        );
    }

    public function test_build_advance_request_without_world_seed_key_leaves_world_seed_json_default(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildAdvanceRequest(
            universeId: 1,
            ticks: 10,
            stateInput: [],
            worldConfig: [
                'world_id' => 3,
                'origin' => 'generic',
                'axioms' => [],
                // no 'world_seed' key — universe never had one assigned.
            ],
        );

        $this->assertSame(
            '',
            $request->getWorldConfig()->getWorldSeedJson(),
            "missing 'world_seed' must leave the proto field at its default ('') — the Rust side ".
            'treats that the same as no seed (falls back to world_id+universe_id), matching pre-M1 behaviour'
        );
    }

    public function test_build_evaluate_rules_request_sets_world_seed(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildEvaluateRulesRequest(
            state: ['tick' => 5, 'universe_id' => 2],
            rulesDsl: 'rule r { when true then event "x" }',
            worldSeed: 987654,
        );

        $this->assertSame(
            987654,
            $request->getWorldSeed(),
            'EvaluateRulesRequest.world_seed (field 3) exists on the wire but was never set — '.
            'every universe shared seed 0, so the rules DSL `chance` gate drew the same '.
            'sequence in every universe'
        );
    }

    public function test_build_evaluate_rules_request_defaults_world_seed_to_zero(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildEvaluateRulesRequest(['tick' => 5]);

        $this->assertSame(
            0,
            $request->getWorldSeed(),
            'callers that have no seed to give must leave the field at the proto default'
        );
    }

    public function test_build_batch_advance_request_propagates_world_config_per_item(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $batch = $builder->buildBatchAdvanceRequest([
            [
                'universe_id' => 10,
                'ticks' => 1,
                'state_input' => [],
                'world_config' => [
                    'world_id' => 7,
                    'origin' => 'generic',
                    'axioms' => [],
                    'world_seed' => ['seed' => 777],
                ],
            ],
            [
                'universe_id' => 11,
                'ticks' => 1,
                'state_input' => [],
                // no world_config on this item — must not crash, and must not fabricate one.
            ],
        ]);

        $requests = iterator_to_array($batch->getRequests());
        $this->assertCount(2, $requests);

        $first = $requests[0]->getWorldConfig();
        $this->assertNotNull(
            $first,
            'buildBatchAdvanceRequest() drops world_config on inner AdvanceRequests — M4 regression'
        );
        $this->assertSame(['seed' => 777], json_decode($first->getWorldSeedJson(), true));

        $this->assertNull(
            $requests[1]->getWorldConfig(),
            'an item with no world_config must not get one fabricated'
        );
    }
}
