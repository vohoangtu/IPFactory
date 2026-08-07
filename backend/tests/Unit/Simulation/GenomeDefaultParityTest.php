<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Services\Ecology\KernelMutationService;
use Tests\TestCase;

/**
 * Khoá genome mặc định phía PHP bằng đúng `impl Default for KernelGenome`
 * trong engine/worldos-core/src/types.rs.
 *
 * Trước P2 có BA bộ mặc định mâu thuẫn (Rust, GrpcRequestBuilder, KernelMutationService),
 * lệch nhau ở diffusion_rate, mutation_rate và complexity_bonus. Hiệu chuẩn ở Task 9 chỉ
 * sửa được một nguồn, nên hai nguồn còn lại sẽ âm thầm ghi đè kết quả.
 */
final class GenomeDefaultParityTest extends TestCase
{
    /**
     * Đọc thẳng từ engine/worldos-core/src/types.rs — nếu Rust đổi mà PHP không đổi,
     * test này đỏ. Đó là mục đích của nó.
     */
    private const RUST_DEFAULTS = [
        'diffusion_rate' => 0.007502435500062972,
        'entropy_coefficient' => 1.8127075739240304,
        'mutation_rate' => 0.02934905167352998,
        'attractor_gravity' => 1.5659595174906036,
        'complexity_bonus' => 1.2935979652903693,
        'entropy_sink_rate' => 0.030719800418673737,
        'entropy_order_coupling' => 2.3390024979827944,
        'param_spread' => 0.8649165706270756,
        'myth_decay_per_tick' => 0.9954972432926025,
        'scar_decay_per_tick' => 0.99283193035378,
    ];

    public function test_php_default_genome_matches_the_rust_kernel(): void
    {
        foreach (self::RUST_DEFAULTS as $key => $expected) {
            $this->assertArrayHasKey(
                $key,
                KernelMutationService::DEFAULT_GENOME,
                "DEFAULT_GENOME thiếu khoá {$key}"
            );
            $this->assertEqualsWithDelta(
                $expected,
                KernelMutationService::DEFAULT_GENOME[$key],
                1e-9,
                "{$key} lệch khỏi mặc định của kernel Rust"
            );
        }
    }

    /**
     * Genome mặc định phải nằm TRONG cửa sổ khả thi của hai hệ số tiêu tán.
     *
     * Phản chiếu `scar_ledger::tests::test_default_genome_lies_inside_the_decay_invariant_windows`
     * phía Rust. Điều kiện dựng lại ĐỘC LẬP từ phát biểu của các test bất biến, không so
     * với hằng `KernelMutationService::SCAR_DECAY_*` — nới hằng đó thì test này vẫn đỏ.
     */
    public function test_default_decay_rates_satisfy_the_ledger_invariants(): void
    {
        $scar = KernelMutationService::DEFAULT_GENOME['scar_decay_per_tick'];
        $myth = KernelMutationService::DEFAULT_GENOME['myth_decay_per_tick'];

        // test_strong_scars_outlive_weak_ones, vế `intensity > 0.1`.
        $this->assertGreaterThan(
            0.1,
            $scar ** 299,
            "scar_decay {$scar} để scar 1.0 tụt xuống <= 0.1 ở tick 299"
        );

        // test_strong_scars_outlive_weak_ones, vế `scars.len() === 1`: scar yếu 0.05 phải
        // bị SCAR_MIN_INTENSITY = 0.02 cắt.
        $this->assertLessThan(
            0.02,
            0.05 * $scar ** 299,
            "scar_decay {$scar} để scar yếu 0.05 sống sót tới tick 299 — sổ còn 2 mục"
        );

        // test_myth_belief_fades_without_new_revelations.
        $this->assertLessThan(
            0.5,
            $myth ** 999,
            "myth_decay {$myth} để myth 1.0 vẫn >= 0.5 ở tick 999"
        );
    }

    /**
     * `mutate()` không được đẩy hai hệ số tiêu tán ra ngoài cửa sổ bất biến.
     *
     * Đây là đường SẢN XUẤT, không phải đường search. Trước Task 9b fix round 1 nó chỉ kẹp
     * `[0.001, 5.0]`, nên hệ số nhân đột biến `[0.8, 1.2]` sinh ra scar_decay ≈ 0.794 —
     * vi phạm bất biến nặng hơn bất cứ điểm nào vòng search từng đề cử. Test chạy với
     * mutation_rate = 1.0 để MỌI chiều chắc chắn bị đột biến.
     */
    public function test_mutate_never_escapes_the_decay_invariant_windows(): void
    {
        $service = new KernelMutationService();

        for ($i = 1; $i <= 25; $i++) {
            $universe = new \App\Modules\World\Models\Universe();
            $universe->id = $i;
            $universe->seed = (string) $i;

            $parent = KernelMutationService::DEFAULT_GENOME;
            $parent['mutation_rate'] = 1.0;
            $child = $service->mutate($parent, $universe);

            $scar = $child['scar_decay_per_tick'];
            $myth = $child['myth_decay_per_tick'];

            $this->assertGreaterThan(0.1, $scar ** 299, "universe {$i}: scar_decay {$scar} phá vế scar mạnh");
            $this->assertLessThan(0.02, 0.05 * $scar ** 299, "universe {$i}: scar_decay {$scar} phá vế scar yếu");
            $this->assertLessThan(0.5, $myth ** 999, "universe {$i}: myth_decay {$myth} phá vế myth phai");
        }
    }

    public function test_there_is_exactly_one_php_source_of_default_genome(): void
    {
        $builder = file_get_contents(
            base_path('app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php')
        );

        $this->assertStringNotContainsString(
            '?? 0.1',
            $builder,
            'GrpcRequestBuilder vẫn tự đoán mặc định thay vì dùng KernelMutationService::DEFAULT_GENOME'
        );
        $this->assertStringContainsString(
            'KernelMutationService::DEFAULT_GENOME',
            $builder,
            'GrpcRequestBuilder phải lấy mặc định từ nguồn chân lý duy nhất'
        );
    }

    public function test_proto_declares_all_ten_genome_fields(): void
    {
        $proto = file_get_contents(base_path('../engine/proto/worldos/simulation.proto'));
        $start = strpos($proto, 'message KernelGenome {');
        $this->assertNotFalse($start, 'không tìm thấy message KernelGenome trong proto');
        $body = substr($proto, $start, strpos($proto, '}', $start) - $start);

        foreach (array_keys(self::RUST_DEFAULTS) as $field) {
            $this->assertStringContainsString(
                $field,
                $body,
                "proto KernelGenome thiếu field {$field} — hợp đồng lệch với kernel Rust"
            );
        }
    }
}
