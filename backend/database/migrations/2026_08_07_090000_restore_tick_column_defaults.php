<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

/**
 * Khôi phục `default(0)` cho hai cột tick.
 *
 * `worlds.global_tick` sinh ra với `default(0)` ở `2026_03_03_080456_add_global_tick_to_worlds`,
 * `universes.current_tick` với `default(0)` ở `2025_02_26_100002_create_universes_table`. Rồi
 * `2026_03_03_080602_upgrade_time_to_big_integer` nới cả hai lên `bigInteger` bằng `->change()`
 * mà chỉ nêu lại kiểu. Từ Laravel 11, `change()` VỨT mọi thuộc tính không được nêu lại, nên
 * default biến mất im lặng: trên schema sạch cả hai thành NOT NULL không default.
 *
 * Đo được trên SQLite `:memory:` của bộ test: `World::create()` hay `Universe::create()` không
 * nêu cột tick là đâm `NOT NULL constraint failed`. `CreateGenesisUniverseAction` từng được vá
 * tại chỗ bằng cách khai tường minh, nhưng `ImportWorldAction` (payload export thiếu tick) và
 * mọi đường ghi tương lai vẫn hỏng — bản vá thật thuộc về schema.
 *
 * Chỉ khôi phục default, cố ý KHÔNG khôi phục `unsigned` của `current_tick` (cũng bị cùng lần
 * `change()` đó vứt): PostgreSQL không có kiểu unsigned, nên nó chưa bao giờ là ràng buộc thật
 * trên DB sản xuất, và đưa nó lại là đổi phạm vi chứ không phải sửa hồi quy.
 */
return new class () extends Migration {
    public function up(): void
    {
        Schema::table('worlds', function (Blueprint $table) {
            $table->bigInteger('global_tick')->default(0)->change();
        });

        Schema::table('universes', function (Blueprint $table) {
            $table->bigInteger('current_tick')->default(0)->change();
        });
    }

    public function down(): void
    {
        Schema::table('worlds', function (Blueprint $table) {
            $table->bigInteger('global_tick')->change();
        });

        Schema::table('universes', function (Blueprint $table) {
            $table->bigInteger('current_tick')->change();
        });
    }
};
