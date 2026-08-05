<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class () extends Migration {
    public function up(): void
    {
        Schema::table('universe_snapshots', function (Blueprint $table): void {
            // 1 = ngữ nghĩa trước P3 (civ_fields bị nhân 0.4, attractor theo ID)
            // 2 = ngữ nghĩa sau P3
            $table->unsignedSmallInteger('schema_version')->default(1)->after('tick');
            $table->index(['universe_id', 'schema_version']);
        });
    }

    public function down(): void
    {
        Schema::table('universe_snapshots', function (Blueprint $table): void {
            $table->dropIndex(['universe_id', 'schema_version']);
            $table->dropColumn('schema_version');
        });
    }
};
