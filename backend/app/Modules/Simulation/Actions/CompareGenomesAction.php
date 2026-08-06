<?php

declare(strict_types=1);

namespace App\Modules\Simulation\Actions;

use App\Contracts\ActionInterface;
use App\Modules\Simulation\Services\Ecology\KernelMutationService;
use App\Modules\World\Models\Universe;

/**
 * So genome của hai vũ trụ, hoặc một vũ trụ với genome mặc định đã hiệu chuẩn.
 */
final class CompareGenomesAction implements ActionInterface
{
    /**
     * @param  array{left_universe_id:int, right_universe_id:?int}  $params
     * @return array{left:array<string,float>, right:array<string,float>, left_label:string, right_label:string}
     */
    public function execute(array $params = []): array
    {
        $left = Universe::findOrFail($params['left_universe_id']);
        $leftGenome = self::normalizeGenome($left->kernel_genome ?? []);

        if (! empty($params['right_universe_id'])) {
            $right = Universe::findOrFail($params['right_universe_id']);

            return [
                'left' => $leftGenome,
                'right' => self::normalizeGenome($right->kernel_genome ?? []),
                'left_label' => $left->name ?? "Universe {$left->id}",
                'right_label' => $right->name ?? "Universe {$right->id}",
            ];
        }

        return [
            'left' => $leftGenome,
            'right' => KernelMutationService::DEFAULT_GENOME,
            'left_label' => $left->name ?? "Universe {$left->id}",
            'right_label' => 'Mặc định đã hiệu chuẩn',
        ];
    }

    /**
     * Rút genome của một universe về đúng mười chiều mà kernel Rust khai báo.
     *
     * `universes.kernel_genome` là cột JSON không ràng buộc: đường mutation
     * (`GenomeAdaptationService` / `UniverseMutationAction`, đăng ký ở
     * `MetaCosmicStage`) vẫn ghi thêm hai khoá cũ `cohesion_bonus`/`cognitive_bias`
     * — cố tình KHÔNG có trong `KernelMutationService::DEFAULT_GENOME` theo quyết
     * định của chủ dự án ở Task 1. `array_merge` một mình chỉ THÊM các khoá đó vào
     * kết quả thay vì lọc chúng ra, nên một so sánh với universe đã từng mutate sẽ
     * trả về 12 khoá ở một vế và 10 ở vế kia. `array_intersect_key` với
     * `DEFAULT_GENOME` làm khoá mẫu giữ hình dạng phản hồi ổn định đúng mười chiều
     * dù cột JSON tích luỹ thêm gì.
     *
     * @param  array<string,float>  $stored
     * @return array<string,float>
     */
    private static function normalizeGenome(array $stored): array
    {
        return array_intersect_key(
            array_merge(KernelMutationService::DEFAULT_GENOME, $stored),
            KernelMutationService::DEFAULT_GENOME
        );
    }
}
