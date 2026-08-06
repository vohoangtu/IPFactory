<?php

declare(strict_types=1);

namespace App\Modules\Simulation\Services\Ecology;

use App\Modules\World\Models\Universe;
use App\Support\Simulation\SimulationPRNG;

/**
 * KernelMutationService – Quản lý "Genotype" của Thiên Đạo (Universe Kernel)
 *
 * Mỗi vũ trụ có một bộ thông số vận hành (Genome).
 * Khi Fork, genome có thể bị đột biến (Mutation) hoặc kết hợp (Recombination).
 */
class KernelMutationService
{
    /**
     * Nguồn chân lý DUY NHẤT của genome mặc định phía PHP.
     *
     * Phản chiếu `impl Default for KernelGenome` trong engine/worldos-core/src/types.rs.
     * GenomeDefaultParityTest khoá hai bên bằng nhau — sửa một bên mà quên bên kia thì test đỏ.
     *
     * Hiệu chuẩn bằng `bin/calibrate` ngày 2026-08-06: hạng 1/200 trial × 3 seed × 2000
     * tick, J = 1.463870 so với baseline (genome tay trước đó) J = 1.033624 (+41.6%).
     * Xem docs/superpowers/specs/2026-08-06-genome-calibration-results.md.
     */
    public const DEFAULT_GENOME = [
        'diffusion_rate' => 0.007502435500062972,      // Tốc độ lan truyền các trường (Beta)
        'entropy_coefficient' => 1.8127075739240304,   // Hệ số sinh entropy (Ec)
        'mutation_rate' => 0.02934905167352998,        // Tỉ lệ đột biến của genome này (Mu)
        'attractor_gravity' => 1.5659595174906036,      // Sức hút của các Attractor Fields
        'complexity_bonus' => 1.2935979652903693,      // Hệ số thưởng cho tri thức/văn minh
        'entropy_sink_rate' => 0.030719800418673737,      // λ_base — tốc độ sink entropy vô điều kiện
        'entropy_order_coupling' => 2.3390024979827944,   // κ — mức tổ chức của zone khuếch đại sink
        'param_spread' => 0.8649165706270756,              // Biên độ biến thiên tham số theo vùng
        'myth_decay_per_tick' => 0.9959050654845132,        // Tốc độ suy giảm huyền thoại mỗi tick
        'scar_decay_per_tick' => 0.9930560938647486,        // Tốc độ suy giảm vết sẹo mỗi tick
    ];

    /**
     * Khởi tạo genome mặc định cho vũ trụ nếu chưa có.
     */
    public function ensureGenome(Universe $universe): void
    {
        if (!$universe->kernel_genome) {
            $universe->kernel_genome = self::DEFAULT_GENOME;
            $universe->save();
        }
    }

    /**
     * Tạo một genome mới dựa trên genome của parent với đột biến.
     */
    public function mutate(array $parentGenome, Universe $universe): array // Added Universe $universe
    {
        $childGenome = $parentGenome;
        $mutationRate = $parentGenome['mutation_rate'] ?? 0.05;

        $prng = SimulationPRNG::forUniverse($universe); // Used SimulationPRNG
        foreach ($childGenome as $key => $value) { // Changed $baseGenome to $childGenome
            if ($prng->nextInt(0, 1000) / 1000 < $mutationRate) { // Used $prng->nextInt
                // Mutate value slightly
                $factor = 0.8 + ($prng->nextInt(0, 400) / 1000);
                $childGenome[$key] = round($value * $factor, 5);

                // Clamp values
                if (in_array($key, ['diffusion_rate', 'mutation_rate', 'param_spread'])) {
                    $childGenome[$key] = max(0.001, min(0.9, $childGenome[$key]));
                } else {
                    $childGenome[$key] = max(0.001, min(5.0, $childGenome[$key]));
                }
            }
        }

        return $childGenome;
    }

    /**
     * Tính toán Fitness Score cho vũ trụ để đánh giá "sức sống bản ngã" (Seleciton phase).
     */
    public function calculateFitness(Universe $universe): float
    {
        $metrics = ($universe->state_vector ?? [])['metrics'] ?? [];

        $order = 1.0 - min(1.0, ($universe->entropy ?? 0.5));
        $knowledge = $metrics['knowledge_core'] ?? 0.1;
        $stability = $universe->structural_coherence ?? 0.5;

        $stateVector = $universe->state_vector ?? [];
        $complexity = (float)($stateVector['phase_score']['information'] ?? 0) * 0.5;

        // Fitness = f(Order, Knowledge, Stability, Complexity)
        $score = ($order * 0.2) + ($knowledge * 0.4) + ($stability * 0.2) + ($complexity * 0.2);

        return round($score, 4);
    }
}
