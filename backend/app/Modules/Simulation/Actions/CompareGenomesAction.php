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
        $leftGenome = array_merge(KernelMutationService::DEFAULT_GENOME, $left->kernel_genome ?? []);

        if (! empty($params['right_universe_id'])) {
            $right = Universe::findOrFail($params['right_universe_id']);

            return [
                'left' => $leftGenome,
                'right' => array_merge(KernelMutationService::DEFAULT_GENOME, $right->kernel_genome ?? []),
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
}
