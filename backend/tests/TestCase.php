<?php

namespace Tests;

use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

abstract class TestCase extends BaseTestCase
{
    protected function setUp(): void
    {
        parent::setUp();

        // Models live under App\Modules\*\Models but factories are flat in
        // Database\Factories — map by class basename so Model::factory() resolves.
        Factory::guessFactoryNamesUsing(
            fn (string $modelName) => 'Database\\Factories\\'.class_basename($modelName).'Factory'
        );

        $this->seedWorldForeignKeyParents();
    }

    /**
     * `worlds` has two foreign keys that a hand-built World::create() always trips:
     * `multiverse_id` -> multiverses, and `primary_ruleset_id`, whose column default
     * is 'realistic_modern' -> ruleset_definitions. Neither parent table is populated
     * by migrations, so any test that builds a world without going through
     * WorldFactory (which stubs the ruleset itself) died on a FOREIGN KEY violation —
     * this was the single cause of 71 of the 91 pre-existing Feature failures.
     *
     * Seeding the two parent rows here rather than in each test keeps the fix in one
     * place; RefreshDatabase rolls them back with everything else. Guarded on table
     * existence so the Unit suite, which mostly never migrates, is untouched.
     */
    private function seedWorldForeignKeyParents(): void
    {
        if (! $this->app || ! Schema::hasTable('ruleset_definitions')) {
            return;
        }

        DB::table('ruleset_definitions')->insertOrIgnore([
            'id' => 'realistic_modern',
            'name' => 'Realistic Modern (test fixture)',
            'created_at' => now(),
            'updated_at' => now(),
        ]);

        if (Schema::hasTable('multiverses')) {
            DB::table('multiverses')->insertOrIgnore([
                'id' => 1,
                'name' => 'Test Multiverse',
                'created_at' => now(),
                'updated_at' => now(),
            ]);
        }
    }
}
