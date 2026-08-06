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
        'myth_decay_per_tick' => 0.9959050654845132,
        'scar_decay_per_tick' => 0.9930560938647486,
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
