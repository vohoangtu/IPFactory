<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Core\Runtime\State\WorldState;
use PHPUnit\Framework\TestCase;

/**
 * `getEntropy()` đọc khoá `entropy`, nhưng nguồn chân lý mà Rust engine trả về là
 * `global_entropy`. `StateSynchronizer:60-61` gán CÙNG MỘT giá trị vào cả hai khoá, nên
 * `entropy` chỉ là bản sao do phía PHP thêm vào.
 *
 * Hệ quả đo được trên stack đã deploy (2026-08-07): universe chạy qua đường không đi qua
 * `StateSynchronizer` (genesis, import, seeder, `WorldRegulatorEngine`, `InjectCrisisAction`)
 * có `state_vector` KHÔNG chứa khoá `entropy`, và `getEntropy()` âm thầm trả 0.0 trong khi
 * `global_entropy` vẫn đúng. Universe 1 ở tick 50: `global_entropy = 0.2299`, khớp cả cột
 * `universes.entropy` lẫn snapshot mới nhất — nhưng gauge hiển thị 0.000 "ổn định", và trạng
 * thái "đang leo" của FE không thể kích hoạt vì đầu vào của nó luôn bằng 0.
 */
final class WorldStateEntropyFallbackTest extends TestCase
{
    public function test_reads_the_entropy_key_when_present(): void
    {
        $state = new WorldState(['entropy' => 0.42, 'global_entropy' => 0.99]);

        $this->assertSame(0.42, $state->getEntropy(), 'khoá `entropy` phải được ưu tiên khi có');
    }

    public function test_falls_back_to_global_entropy_when_the_copy_is_missing(): void
    {
        $state = new WorldState(['global_entropy' => 0.2299]);

        $this->assertSame(
            0.2299,
            $state->getEntropy(),
            'thiếu bản sao `entropy` thì phải đọc nguồn `global_entropy`, không trả 0.0',
        );
    }

    public function test_returns_zero_only_when_neither_key_exists(): void
    {
        $state = new WorldState([]);

        $this->assertSame(0.0, $state->getEntropy());
    }

    public function test_a_real_zero_entropy_is_not_mistaken_for_a_missing_key(): void
    {
        $state = new WorldState(['entropy' => 0.0, 'global_entropy' => 0.87]);

        $this->assertSame(
            0.0,
            $state->getEntropy(),
            'entropy = 0.0 là một giá trị hợp lệ, không phải dấu hiệu thiếu khoá',
        );
    }

    public function test_setter_keeps_both_keys_in_step(): void
    {
        $state = new WorldState(['entropy' => 0.1, 'global_entropy' => 0.1]);
        $state->setEntropy(0.55);

        $this->assertSame(0.55, $state->getEntropy());
        $this->assertSame(
            0.55,
            $state->get('global_entropy'),
            'ghi entropy mà để global_entropy lệch lại tạo ra đúng loại mâu thuẫn hai nguồn này',
        );
    }
}
