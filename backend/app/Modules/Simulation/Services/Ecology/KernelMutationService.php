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
     * Hiệu chuẩn bằng `bin/calibrate` ngày 2026-08-06, vòng Task 9b (fix round 1):
     * hạng 1/1000 trial × 3 seed × 2000 tick, J = 3.856349 so với genome vòng Task 9
     * chấm bằng CÙNG hàm mục tiêu, J = 0.700462.
     *
     * KHÔNG so được với con số J = 1.463870 (+41.6%) của vòng Task 9 — hàm mục tiêu đã
     * đổi ở Task 9b (`target_event_density` 20.0 → 361.0, suy từ đo đạc), nên thang điểm
     * khác hẳn; chỉ so được trong cùng một vòng.
     *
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
        'myth_decay_per_tick' => 0.9954972432926025,        // Tốc độ suy giảm huyền thoại mỗi tick
        'scar_decay_per_tick' => 0.99283193035378,        // Tốc độ suy giảm vết sẹo mỗi tick
    ];

    /**
     * Cửa sổ khả thi của hai hệ số tiêu tán — PHẢN CHIẾU
     * `engine/worldos-core/src/scar_ledger.rs::{SCAR_DECAY_MIN, SCAR_DECAY_MAX, MYTH_DECAY_MAX}`.
     *
     * Đây KHÔNG phải cận tuỳ ý: chúng suy ra từ chính các assertion của
     * `scar_ledger::tests::{test_strong_scars_outlive_weak_ones,
     * test_myth_belief_fades_without_new_revelations}`.
     *   - scar > 0.1^(1/299) = 0.992329  (scar mạnh 1.0 còn > 0.1 ở tick 299)
     *   - scar < 0.4^(1/299) = 0.996940  (scar yếu 0.05 bị cắt, sổ còn đúng 1 mục)
     *   - myth < 0.5^(1/999) = 0.999306  (myth 1.0 phai xuống < 0.5 ở tick 999)
     *
     * `mutate()` PHẢI kẹp theo hai dải này. Trước Task 9b fix round 1 nó chỉ kẹp
     * `[0.001, 5.0]`, nên một fork nhân hệ số 0.8 sinh ra scar_decay ≈ 0.794 — vi phạm bất
     * biến nặng hơn bất cứ điểm nào vòng search từng đề cử. Đường SEARCH đã được canh từ
     * round 0; đường SẢN XUẤT thì chưa, cho tới đây.
     */
    public const SCAR_DECAY_MIN = 0.9928;

    public const SCAR_DECAY_MAX = 0.9965;

    public const MYTH_DECAY_MIN = 0.98;

    public const MYTH_DECAY_MAX = 0.9990;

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
                // KHÔNG làm tròn. Bản trước có `round($value * $factor, 5)`, tức độ phân
                // giải 1e-5 tuyệt đối trên MỌI chiều — trong khi genome đã hiệu chuẩn có
                // `diffusion_rate = 0.0075024355`, nên 5 chữ số thập phân vứt đi khoảng
                // 0,13% mỗi lần chạm và hai chiều tiêu tán (cửa sổ khả thi rộng 0.0037)
                // chỉ còn ~370 giá trị phân biệt được. Làm tròn ở đây không mua được gì:
                // giá trị đi thẳng vào cột JSON, không có định dạng hiển thị nào phụ thuộc.
                $childGenome[$key] = $value * $factor;

                // Clamp values. Hai hệ số tiêu tán có cửa sổ RIÊNG suy từ bất biến engine
                // (xem hằng ở trên) — kẹp chung [0.001, 5.0] cho phép 0.794 và phá vỡ
                // scar_ledger::tests::test_strong_scars_outlive_weak_ones.
                if ($key === 'scar_decay_per_tick') {
                    $childGenome[$key] = max(self::SCAR_DECAY_MIN, min(self::SCAR_DECAY_MAX, $childGenome[$key]));
                } elseif ($key === 'myth_decay_per_tick') {
                    $childGenome[$key] = max(self::MYTH_DECAY_MIN, min(self::MYTH_DECAY_MAX, $childGenome[$key]));
                } elseif (in_array($key, ['diffusion_rate', 'mutation_rate', 'param_spread'])) {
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
