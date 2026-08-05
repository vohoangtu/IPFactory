<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Core\Runtime\Stages\MetaCosmicStage;
use ReflectionClass;
use Tests\TestCase;

final class NoDoubleFieldDiffusionTest extends TestCase
{
    /**
     * civ_fields đã được khuếch tán trong kernel Rust (systems/diffusion.rs).
     * Laravel không được khuếch tán lần hai — xem
     * docs/superpowers/plans/2026-08-04-worldos-math-p3-semantics.md Task 5.
     */
    public function test_meta_cosmic_stage_does_not_depend_on_field_diffusion_engine(): void
    {
        $constructor = (new ReflectionClass(MetaCosmicStage::class))->getConstructor();
        $this->assertNotNull($constructor);

        $types = [];
        foreach ($constructor->getParameters() as $param) {
            $type = $param->getType();
            if ($type instanceof \ReflectionNamedType) {
                $types[] = $type->getName();
            }
        }

        $this->assertNotContains(
            \App\Modules\Intelligence\Services\FieldDiffusionEngine::class,
            $types,
            'MetaCosmicStage vẫn khuếch tán civ_fields lần thứ hai sau kernel Rust',
        );
    }
}
