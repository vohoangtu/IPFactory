<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Contracts\SimulationEngineClientInterface;
use App\Modules\Intelligence\Entities\ActorEntity;
use App\Modules\Simulation\Core\Runtime\RuleVM\DslPayload;
use App\Modules\Simulation\Core\Runtime\RuleVM\EffectExecutor;
use App\Modules\Simulation\Core\Runtime\RuleVM\RuleVmService;
use App\Modules\Simulation\Core\Runtime\Stages\VectorizedActorStage;
use App\Modules\Simulation\Core\Runtime\State\StateManager;
use App\Modules\Simulation\Core\Runtime\State\WorldState;
use App\Modules\Simulation\Services\Core\FfiActorEngine;
use App\Modules\Simulation\Services\Core\Grpc\GrpcRequestBuilder;
use App\Modules\Simulation\Services\Core\RuleMutationService;
use App\Modules\Simulation\Services\Cosmology\AxiomRegistry;
use App\Modules\World\Models\Universe;
use Tests\TestCase;

final class WorldSeedPropagationTest extends TestCase
{
    // ------------------------------------------------------------------
    // Step 1 (brief): GrpcRequestBuilder sets the field on the proto
    // request. These two prove the proto regeneration worked and that
    // buildProcessActorsSoaRequest() accepts/forwards worldSeed — they do
    // NOT prove anything about the production call sites that are supposed
    // to feed a real seed into this builder. See the two tests below for
    // that.
    //
    // Deviation from the brief's literal snippet: the brief's calls omit
    // heroicTypes/lineageIds/memes, which are required (no default) params
    // on buildProcessActorsSoaRequest() independently of this task —
    // running the brief's snippet verbatim throws ArgumentCountError
    // before either assertion runs. Added heroicTypes/lineageIds/memes
    // with a matching single-element array; no assertion or expected
    // value was changed.
    // ------------------------------------------------------------------

    public function test_request_builder_sets_world_seed(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildProcessActorsSoaRequest(
            tick: 10,
            worldSeed: 4242,
            ids: [1],
            zoneIds: [0],
            hunger: [0.5],
            energy: [0.5],
            fear: [0.5],
            trauma: [0.5],
            heroicTypes: [0],
            lineageIds: [0],
            memes: [0],
            traitsMatrix: array_fill(0, 17, 0.5),
        );

        $this->assertSame(4242, (int) $request->getWorldSeed());
    }

    public function test_world_seed_defaults_to_zero_when_universe_has_none(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildProcessActorsSoaRequest(
            tick: 10,
            worldSeed: 0,
            ids: [1],
            zoneIds: [0],
            hunger: [0.5],
            energy: [0.5],
            fear: [0.5],
            trauma: [0.5],
            heroicTypes: [0],
            lineageIds: [0],
            memes: [0],
            traitsMatrix: array_fill(0, 17, 0.5),
        );

        $this->assertSame(0, (int) $request->getWorldSeed());
    }

    // ------------------------------------------------------------------
    // Chain tests: prove the seed survives from Universe::$seed, through
    // the REAL VectorizedActorStage::run() production call site, through
    // the REAL FfiActorEngine::processActorsSoa() forwarding code, and
    // arrives at whatever implements SimulationEngineClientInterface.
    // Nothing here is mocked except the interface itself (the gRPC/HTTP
    // wire boundary) — VectorizedActorStage and FfiActorEngine are the
    // genuine production classes.
    //
    // Bite-check (see task-6-report.md): reverting VectorizedActorStage's
    // `$worldSeed = (int) ($universe->seed ?? 0);` line and the extra
    // constructor argument on the processActorsSoa() call makes this test
    // a compile error (TypeError: too few arguments / undefined variable),
    // not a silent pass — this is not a vacuous assertion.
    // ------------------------------------------------------------------

    public function test_vectorized_actor_stage_forwards_universe_seed_to_engine(): void
    {
        $capturedSeed = null;

        $stage = $this->buildVectorizedActorStage(function (int $tick, int $worldSeed) use (&$capturedSeed) {
            $capturedSeed = $worldSeed;
        });

        $universe = new Universe();
        $universe->id = 777;
        $universe->seed = 4242;

        $stage->run($universe, 10);

        $this->assertSame(4242, $capturedSeed, 'VectorizedActorStage must forward Universe::$seed as the worldSeed argument');
    }

    public function test_vectorized_actor_stage_defaults_to_zero_when_universe_seed_unset(): void
    {
        $capturedSeed = null;

        $stage = $this->buildVectorizedActorStage(function (int $tick, int $worldSeed) use (&$capturedSeed) {
            $capturedSeed = $worldSeed;
        });

        $universe = new Universe();
        $universe->id = 778;
        // $universe->seed intentionally left unset (mirrors a universe row
        // whose `seed` column has never been assigned).

        $stage->run($universe, 10);

        $this->assertSame(0, $capturedSeed, 'Missing Universe::$seed must fall back to 0, not null or a fatal error');
    }

    // ------------------------------------------------------------------
    // Rules-DSL path. EvaluateRulesRequest.world_seed (field 3) has existed
    // on the wire since the P0 branch, but buildEvaluateRulesRequest()
    // never set it and nothing upstream carried a seed — so every universe
    // evaluated its rules under seed 0 and a `chance` gate drew the same
    // sequence everywhere. These tests pin the whole chain:
    // WorldState['world_seed'] → RuleVmService → engine client.
    // ------------------------------------------------------------------

    public function test_rule_vm_forwards_world_seed_from_state_to_engine(): void
    {
        $capturedSeed = null;
        $service = $this->buildRuleVmService(function (int $worldSeed) use (&$capturedSeed) {
            $capturedSeed = $worldSeed;
        });

        // entropy > 0.9 makes CausalCacheService bypass its cache, so the
        // spy sees the real call rather than a memoised result.
        $state = new WorldState(['universe_id' => 5, 'world_seed' => 4242, 'entropy' => 0.95]);

        $service->evaluateWithResults($state, new DslPayload('rule r { }'), 10);

        $this->assertSame(4242, $capturedSeed, 'RuleVmService must forward the state world_seed to evaluateRules()');
    }

    public function test_rule_vm_world_seed_defaults_to_zero_when_state_has_none(): void
    {
        $capturedSeed = null;
        $service = $this->buildRuleVmService(function (int $worldSeed) use (&$capturedSeed) {
            $capturedSeed = $worldSeed;
        });

        $state = new WorldState(['universe_id' => 6, 'entropy' => 0.95]);

        $service->evaluateWithResults($state, new DslPayload('rule r { }'), 10);

        $this->assertSame(0, $capturedSeed, 'a state with no world_seed must fall back to 0, not null');
    }

    /**
     * Wires the real RuleVmService against a spy engine client that records
     * the worldSeed argument evaluateRules() was called with.
     */
    private function buildRuleVmService(callable $onEvaluateRules): RuleVmService
    {
        return new RuleVmService(
            $this->buildSpyClient(fn () => null, $onEvaluateRules),
            app(AxiomRegistry::class),
            app(EffectExecutor::class),
            app(RuleMutationService::class),
        );
    }

    /**
     * Wires a VectorizedActorStage with one alive actor and a spy
     * SimulationEngineClientInterface that records the ($tick, $worldSeed)
     * it was called with, via the real FfiActorEngine in between.
     */
    private function buildVectorizedActorStage(callable $onProcessActorsSoa): VectorizedActorStage
    {
        $actor = new ActorEntity(
            id: 1,
            universeId: 777,
            name: 'Test Actor',
            archetype: 'Commoner',
            metrics: ['needs' => ['hunger' => 0.5, 'safety' => 0.5], 'energy' => 100.0, 'trauma' => 0.0],
            isAlive: true,
        );

        $state = new WorldState();
        $state->setActorEntities([$actor]);

        $stateManager = $this->createMock(StateManager::class);
        $stateManager->method('get')->willReturn($state);

        $ffiActorEngine = new FfiActorEngine($this->buildSpyClient($onProcessActorsSoa, fn () => null));

        return new VectorizedActorStage($ffiActorEngine, $stateManager);
    }

    /**
     * A spy SimulationEngineClientInterface: records what processActorsSoa()
     * and evaluateRules() were called with, returns the minimum shape each
     * caller needs.
     */
    private function buildSpyClient(callable $onProcessActorsSoa, callable $onEvaluateRules): SimulationEngineClientInterface
    {
        return new class ($onProcessActorsSoa, $onEvaluateRules) implements SimulationEngineClientInterface {
            public function __construct(private $onProcessActorsSoa, private $onEvaluateRules)
            {
            }

            public function advance(int $universeId, int $ticks, array $stateInput = [], ?array $worldConfig = null): array
            {
                return ['ok' => true];
            }

            public function merge(string $stateA, string $stateB): array
            {
                return ['ok' => true];
            }

            public function batchAdvance(array $requests): array
            {
                return ['responses' => []];
            }

            public function analyzeTrajectory(array $points, float $threshold = 0.1): array
            {
                return [];
            }

            public function evaluateRules(array $state, ?string $rulesDsl = null, int $worldSeed = 0): array
            {
                ($this->onEvaluateRules)($worldSeed);

                return ['ok' => true, 'outputs' => []];
            }

            public function processActorsSoa(
                int $tick,
                int $worldSeed,
                array $ids,
                array $zoneIds,
                array $hunger,
                array $energy,
                array $fear,
                array $trauma,
                array $heroicTypes,
                array $lineageIds,
                array $memes,
                array $traitsMatrix,
                array $behaviorStates = [],
                array $behaviorGraphs = [],
                array $archetypes = [],
                array $socialGraph = [],
                array $edicts = [],
                array $factionIds = [],
                array $factionLoyalty = [],
                bool $isObserved = false,
                array $narrativeContext = [],
                array $factionRelations = [],
                array $beliefDefinitions = [],
                array $beliefAlignments = [],
                array $techDefinitions = [],
                array $actorTechLevels = []
            ): array {
                ($this->onProcessActorsSoa)($tick, $worldSeed);

                return array_fill(0, count($ids), [
                    'action_id' => 0,
                    'new_hunger' => 0.5,
                    'new_energy' => 0.5,
                    'new_trauma' => 0.0,
                ]);
            }

            public function processFieldsV7(array $fields, array $neighborCounts, array $neighborOffsets, array $neighbors, float $diffusionRate, float $preservationRate): array
            {
                return $fields;
            }

            public function computeMetabolismGrid(array $populations, array $biomasses, array $industries, float $efficiency, float $baseEnergy): array
            {
                return ['total_waste' => 0.0, 'net_energies' => []];
            }

            public function calculateVocationAlignment(array $actorMotivation, array $targetProfile): float
            {
                return 0.5;
            }

            public function getCombinedGravity(array $rulesets): float
            {
                return 1.0;
            }
        };
    }
}
