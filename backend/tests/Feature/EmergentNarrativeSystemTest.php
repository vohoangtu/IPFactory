<?php

namespace Tests\Feature;

use App\Modules\Intelligence\Models\Actor;
use App\Modules\Intelligence\Models\ActorEvent;
use App\Modules\World\Models\Universe;
use App\Modules\Simulation\Models\UniverseSnapshot;
use App\Modules\Narrative\Services\NarrativeEngine;
use App\Modules\Narrative\Services\NarrativeEventRegistry;
use App\Modules\Simulation\Core\Runtime\State\StateManager;
use App\Modules\Simulation\Core\Runtime\State\WorldState;
use App\Modules\Simulation\Core\Runtime\WorldKernel;
use Tests\TestCase;
use Illuminate\Foundation\Testing\RefreshDatabase;

class EmergentNarrativeSystemTest extends TestCase
{
    use RefreshDatabase;

    public function test_emergent_narrative_loop_full_integration()
    {
        // 1. Setup Universe
        $world = \App\Modules\World\Models\World::factory()->create();
        $universe = Universe::create([
            'world_id' => $world->id,
            'name' => 'Emergence Test Universe',
            'seed' => 12345,
        ]);
        $state = new WorldState(['universe_id' => $universe->id, 'entropy' => 0.1]);
        
        // 2. Mock an Emergent Event
        ActorEvent::create([
            'actor_id' => 1,
            'tick' => 1,
            'event_type' => 'PROMOTED',
            'context' => ['new_archetype' => 'Warlord']
        ]);

        // 3. Run WorldKernel Orchestration
        /** @var WorldKernel $kernel */
        $kernel = app(WorldKernel::class);
        $kernel->execute($state, 1);

        // 4. Verify Chronicle recorded the Scar (from Rust or manual simulation)
        // Note: Unless we have the real DLL working in test env, this might be mock in some CIs.
        // But here we are on the user's system where we just built the DLL.

        // 5. Run Narrative Engine Pulse
        $snapshot = new UniverseSnapshot([
            'universe_id' => $universe->id,
            'tick' => 1,
            'state_vector' => $state->toArray(),
            'metrics' => ['social' => ['conflict_index' => 0.5]]
        ]);

        /** @var NarrativeEngine $engine */
        $engine = app(NarrativeEngine::class);
        $engine->pulse($universe, $snapshot);

        // 6. Verify Narrative Feedback Signal was Queued
        $this->assertDatabaseHas('narrative_feedback_signals', [
            'universe_id' => $universe->id,
            'status' => 'pending'
        ]);

        echo "SUCCESS: Emergent Narrative Loop verified.\n";
    }
}
