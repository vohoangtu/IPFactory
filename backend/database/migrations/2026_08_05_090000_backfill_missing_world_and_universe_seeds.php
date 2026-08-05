<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

/**
 * P0 (determinism): give every existing world and universe a recorded seed.
 *
 * The `creating` hooks on World and Universe only cover rows made from now on.
 * Rows that already exist sit at universes.seed = 0 and worlds.world_seed
 * without a 'seed' key, which means the kernel keeps deriving their seed from
 * the world_id + universe_id fallback — shared trajectories and collisions
 * (world 3 / universe 7 and world 7 / universe 3 both give 10).
 *
 * Rows that already carry a seed are left exactly as they are: replay of a
 * forked or imported universe must not change.
 */
return new class () extends Migration {
    public function up(): void
    {
        DB::table('universes')
            ->select('id')
            ->where(function ($q) {
                $q->whereNull('seed')->orWhere('seed', 0);
            })
            ->orderBy('id')
            ->chunk(500, function ($universes) {
                foreach ($universes as $universe) {
                    // Per row, not one shared value: a single UPDATE with one
                    // constant would leave every backfilled universe drawing
                    // the same sequence as the others.
                    DB::table('universes')
                        ->where('id', $universe->id)
                        ->update(['seed' => random_int(1, 2147483647)]);
                }
            });

        DB::table('worlds')
            ->select('id', 'world_seed')
            ->orderBy('id')
            ->chunk(500, function ($worlds) {
                foreach ($worlds as $world) {
                    $seed = json_decode((string) ($world->world_seed ?? ''), true);
                    if (! is_array($seed)) {
                        $seed = [];
                    }
                    if (! empty($seed['seed'])) {
                        continue;
                    }

                    $seed['seed'] = random_int(1, 2147483647);

                    DB::table('worlds')
                        ->where('id', $world->id)
                        ->update(['world_seed' => json_encode($seed)]);
                }
            });
    }

    public function down(): void
    {
        // Irreversible on purpose. A backfilled seed is indistinguishable from
        // one assigned at creation or by a fork, so zeroing them out again
        // would destroy real seeds. Nothing here is destructive to roll back.
    }
};
