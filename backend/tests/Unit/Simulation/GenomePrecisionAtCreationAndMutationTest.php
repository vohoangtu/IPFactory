<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Intelligence\Actions\UniverseMutationAction;
use App\Modules\Simulation\Services\Ecology\KernelMutationService;
use App\Modules\World\Models\Universe;
use App\Modules\WorldOS\Actions\CreateGenesisUniverseAction;
use App\Support\Simulation\SimulationPRNG;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

/**
 * Ba khiếm khuyết cùng một họ, tìm ra ở vòng review cuối P2: đường TẠO và đường ĐỘT BIẾN
 * phía PHP đều ghi đè kết quả hiệu chuẩn, mỗi chỗ một kiểu.
 */
final class GenomePrecisionAtCreationAndMutationTest extends TestCase
{
    use RefreshDatabase;

    /**
     * `CreateGenesisUniverseAction` từng gán `'kernel_genome' => $data['axioms']`.
     *
     * Axiom là luật vật lý của thế giới, không phải mười chiều tham số của kernel. Gán đó
     * chưa bao giờ chạy vì `kernel_genome` không nằm trong `$fillable`, nên nó là lỗi TIỀM
     * ẨN: nó tự bật ngay khi ai đó thêm cột vào `$fillable`. Test này khoá kết quả ở mức
     * HÀNH VI (cột không được chứa khoá axiom), nên nó bắt cả trường hợp đó lẫn trường hợp
     * ai đó gán sai lần nữa.
     *
     * Cột để RỖNG là đúng, không phải thiếu sót: rỗng nghĩa là "dùng mặc định của kernel",
     * và mặc định của kernel LÀ genome đã hiệu chuẩn.
     */
    public function test_a_genesis_universe_never_gets_axioms_written_into_its_genome(): void
    {
        $universe = (new CreateGenesisUniverseAction())->doExecute([
            'name' => 'Genesis probe',
            'base_genre' => 'fantasy',
            'axioms' => ['gravity' => 9.81, 'lightspeed' => 299_792_458],
        ]);

        $stored = $universe->fresh()->kernel_genome ?? [];

        $this->assertArrayNotHasKey(
            'gravity',
            $stored,
            'axiom bị đổ vào cột genome — đó là lỗi gốc mà test này tồn tại để chặn'
        );
        $this->assertArrayNotHasKey('lightspeed', $stored);

        // Bất kỳ khoá nào có mặt cũng phải là một chiều genome thật.
        foreach (array_keys($stored) as $key) {
            $this->assertArrayHasKey(
                $key,
                KernelMutationService::DEFAULT_GENOME,
                "kernel_genome chứa khoá {$key} không phải chiều genome"
            );
        }
    }

    /** Axiom đi về đúng cột của nó thay vì biến mất. */
    public function test_a_genesis_universe_keeps_its_axioms_in_the_axioms_column(): void
    {
        $universe = (new CreateGenesisUniverseAction())->doExecute([
            'name' => 'Axiom probe',
            'axioms' => ['gravity' => 9.81],
        ]);

        $this->assertSame(['gravity' => 9.81], $universe->fresh()->axioms);
    }

    /**
     * `mutate()` từng làm tròn 5 chữ số thập phân, tức độ phân giải 1e-5 TUYỆT ĐỐI trên
     * mọi chiều — trong khi `diffusion_rate = 0.0075024355`.
     *
     * Ép mutation_rate = 1.0 để mọi gene chắc chắn bị chạm, rồi đòi ít nhất một gene giữ
     * lại phần thập phân mà 5 chữ số sẽ cắt mất.
     */
    public function test_mutation_does_not_quantise_away_the_calibrated_precision(): void
    {
        $universe = Universe::factory()->create();
        $parent = KernelMutationService::DEFAULT_GENOME;
        $parent['mutation_rate'] = 1.0;

        $child = (new KernelMutationService())->mutate($parent, $universe);

        $survivors = 0;
        foreach ($child as $key => $value) {
            if (abs($value - round($value, 5)) > 1e-12) {
                $survivors++;
            }
        }

        $this->assertGreaterThan(
            0,
            $survivors,
            'mọi gene con đều trùng khít với chính nó làm tròn 5 chữ số — làm tròn vẫn còn'
        );
    }

    /**
     * `UniverseMutationAction::mutateGene()` kẹp sàn ở 0.01, trong khi genome đã hiệu chuẩn
     * có `diffusion_rate = 0.0075`. Sàn đó NÂNG gene lên 33% ngay lần đột biến đầu tiên,
     * bất kể drift âm hay dương — ghi đè chứ không phải đột biến.
     *
     * `mutation_rate` đặt rất nhỏ nên drift gần như bằng 0: gene phải ở lại quanh giá trị
     * đã hiệu chuẩn, không nhảy lên sàn.
     */
    public function test_the_mutation_floor_does_not_lift_a_calibrated_gene(): void
    {
        $universe = Universe::factory()->create();
        $genome = KernelMutationService::DEFAULT_GENOME;
        $genome['mutation_rate'] = 1e-9;
        $universe->kernel_genome = $genome;
        $universe->save();

        (new UniverseMutationAction())->mutate($universe, SimulationPRNG::forUniverse($universe));

        $mutated = (float) $universe->fresh()->kernel_genome['diffusion_rate'];

        $this->assertLessThan(
            0.01,
            $mutated,
            'sàn kẹp 0.01 vẫn nâng diffusion_rate 0.0075 lên — hiệu chuẩn bị ghi đè'
        );
        $this->assertEqualsWithDelta(
            KernelMutationService::DEFAULT_GENOME['diffusion_rate'],
            $mutated,
            1e-6,
            'drift ~0 mà gene vẫn đổi đáng kể'
        );
    }
}
