<?php

namespace App\Modules\Intelligence\Actions;

use App\Modules\World\Models\Universe;
use App\Support\Simulation\SimulationPRNG;

/**
 * Phase 31: Universe Mutation Action.
 * Mutates the kernel_genome of a universe when fitness conditions are met.
 */
class UniverseMutationAction implements \App\Contracts\ActionInterface
{
    /**
     * Mutate the genome of the universe.
     */
    public function mutate(Universe $universe, SimulationPRNG $rng): void
    {
        $genome = $universe->kernel_genome ?? [
            'diffusion_rate' => 0.1,
            'mutation_rate' => 0.05,
            'cohesion_bonus' => 1.0
        ];

        $mutationRate = (float) ($genome['mutation_rate'] ?? 0.05);

        // Mutate each gene slightly
        $genome['diffusion_rate'] = $this->mutateGene($genome['diffusion_rate'] ?? 0.1, $mutationRate, $rng);
        $genome['mutation_rate'] = $this->mutateGene($genome['mutation_rate'] ?? 0.05, $mutationRate * 0.5, $rng);
        $genome['cohesion_bonus'] = $this->mutateGene($genome['cohesion_bonus'] ?? 1.0, $mutationRate, $rng);

        $universe->kernel_genome = $genome;
        $universe->save();
    }

    /**
     * Sàn kẹp và làm tròn ở đây đều nhỏ hơn genome đã hiệu chuẩn của P2, nên cả hai đều
     * từng viết đè lên kết quả hiệu chuẩn:
     *
     *   - `round(..., 4)` cho độ phân giải 1e-4 tuyệt đối, trong khi
     *     `diffusion_rate = 0.0075024355`. Tức mỗi lần chạm gene đó là lượng tử hoá ~1,3%.
     *   - `max(0.01, ...)` NÂNG `diffusion_rate` từ 0.0075 lên 0.01 ngay lần đột biến đầu
     *     tiên — tăng 33%, và luôn tăng, bất kể `$drift` âm hay dương. Đó không còn là đột
     *     biến mà là ghi đè. Sàn hạ xuống 0.001, khớp với `KernelMutationService::mutate()`,
     *     và nằm dưới mọi chiều của genome đã hiệu chuẩn.
     *
     * Trần 2.0 giữ nguyên: ba gene hàm này chạm đều nằm xa dưới nó.
     */
    private function mutateGene(float $value, float $rate, SimulationPRNG $rng): float
    {
        // Drift by +/- mutation rate
        $drift = ($rng->nextFloat() * 2 - 1) * $rate;

        return max(0.001, min(2.0, $value + $drift));
    }
}
