<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Actions\CompareGenomesAction;
use App\Modules\Simulation\Services\Ecology\KernelMutationService;
use App\Modules\World\Models\Universe;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

/**
 * Fix round 1 (P2 Task 10): `universes.kernel_genome` là cột JSON không ràng
 * buộc. Đường mutation (`GenomeAdaptationService`/`UniverseMutationAction`,
 * đăng ký ở `MetaCosmicStage`) vẫn ghi hai khoá cũ `cohesion_bonus`/
 * `cognitive_bias` — cố tình bị loại khỏi `KernelMutationService::DEFAULT_GENOME`
 * theo quyết định của chủ dự án ở Task 1. `array_merge(DEFAULT_GENOME, $stored)`
 * chỉ THÊM khoá thừa vào kết quả chứ không lọc — universe đã mutate qua đường
 * đó trả về 12 khoá, còn genome mặc định chỉ có 10, làm FE
 * `right[key].toFixed(4)` ném `TypeError` khi `key` là khoá thừa.
 */
final class CompareGenomesActionTest extends TestCase
{
    use RefreshDatabase;

    public function test_legacy_keys_outside_the_kernel_genome_are_dropped_from_the_response(): void
    {
        $universe = Universe::factory()->create([
            'kernel_genome' => array_merge(KernelMutationService::DEFAULT_GENOME, [
                'cohesion_bonus' => 1.2,
                'cognitive_bias' => 1.5,
            ]),
        ]);

        $result = app(CompareGenomesAction::class)->execute([
            'left_universe_id' => $universe->id,
            'right_universe_id' => null,
        ]);

        $this->assertArrayNotHasKey('cohesion_bonus', $result['left'], 'legacy key must not leak into the comparison payload');
        $this->assertArrayNotHasKey('cognitive_bias', $result['left'], 'legacy key must not leak into the comparison payload');
        $this->assertSame(
            array_keys(KernelMutationService::DEFAULT_GENOME),
            array_keys($result['left']),
            'response shape must be exactly the ten kernel-declared dimensions, regardless of what the JSON column accumulated'
        );
    }

    public function test_comparing_two_universes_also_drops_legacy_keys_on_both_sides(): void
    {
        $left = Universe::factory()->create([
            'kernel_genome' => array_merge(KernelMutationService::DEFAULT_GENOME, [
                'cohesion_bonus' => 0.9,
            ]),
        ]);
        $right = Universe::factory()->create([
            'kernel_genome' => array_merge(KernelMutationService::DEFAULT_GENOME, [
                'cognitive_bias' => 2.1,
            ]),
        ]);

        $result = app(CompareGenomesAction::class)->execute([
            'left_universe_id' => $left->id,
            'right_universe_id' => $right->id,
        ]);

        $this->assertArrayNotHasKey('cohesion_bonus', $result['left']);
        $this->assertArrayNotHasKey('cognitive_bias', $result['right']);
        $this->assertSame(array_keys(KernelMutationService::DEFAULT_GENOME), array_keys($result['left']));
        $this->assertSame(array_keys(KernelMutationService::DEFAULT_GENOME), array_keys($result['right']));
    }
}
