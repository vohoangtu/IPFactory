<?php

namespace App\Modules\WorldOS\Actions;

use App\Contracts\ActionInterface;
use App\Modules\World\Models\Universe;
use App\Modules\World\Models\World;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;

class CreateGenesisUniverseAction implements ActionInterface
{
    /**
     * Create a new World and its first Genesis Universe.
     *
     * @param array $data {
     *   name: string,
     *   slug: ?string,
     *   base_genre: string,
     *   axioms: array,
     *   initial_state: ?array
     * }
     * @return Universe
     */
    public function execute(mixed ...$args): mixed
    {
        return $this->doExecute($args[0]);
    }

    public function doExecute(array $data): Universe
    {
        return DB::transaction(function () use ($data) {
            $name = $data['name'];
            $slug = $data['slug'] ?? Str::slug($name) . '-' . Str::random(6);

            // 1. Create World
            $world = World::create([
                'name' => $name,
                'slug' => $slug,
                'base_genre' => $data['base_genre'] ?? 'fantasy',
                'current_genre' => $data['base_genre'] ?? 'fantasy',
                'axiom' => $data['axioms'] ?? [],
                'origin' => 'observer_genesis',
                'is_autonomic' => true,
                // `worlds.global_tick` được khai `default(0)` ở migration gốc, nhưng
                // `2026_03_03_080602_upgrade_time_to_big_integer` gọi `->change()` mà không
                // khai lại default — từ Laravel 11, `change()` VỨT mọi thuộc tính không
                // được nêu lại, nên cột thành NOT NULL không default. Đo được: dựng schema
                // sạch rồi chạy action này là dính "NOT NULL constraint failed:
                // worlds.global_tick". Khai tường minh ở đây; thế giới genesis bắt đầu ở
                // tick 0, nên đây là giá trị đúng chứ không phải mẹo vá.
                'global_tick' => 0,
            ]);

            // 2. Create Genesis Universe
            $universe = Universe::create([
                'world_id' => $world->id,
                'name' => "Genesis of " . $name,
                'status' => 'active',
                'current_tick' => 0,
                'entropy' => data_get($data, 'initial_state.entropy', 0.0),
                'structural_coherence' => 1.0,
                'state_vector' => $data['initial_state'] ?? [
                    'entropy' => 0.0,
                    'stability_index' => 1.0,
                    'metrics' => []
                ],
            ]);

            // `kernel_genome` từng được gán bằng `$data['axioms']` NGAY TRONG mảng
            // `Universe::create()` ở trên. Hai lỗi chồng nhau:
            //
            //   1. Axiom không phải genome. Axiom là luật vật lý của thế giới (đã ghi
            //      đúng chỗ ở `worlds.axiom` phía trên); genome là mười chiều tham số vận
            //      hành của kernel. Đổ cái này vào cột kia cho ra một `kernel_genome`
            //      toàn khoá lạ, và vì `ensureGenome()` chỉ ghi khi cột RỖNG, vũ trụ đó
            //      sẽ không bao giờ nhận genome đã hiệu chuẩn.
            //   2. Nó chưa bao giờ chạy: `kernel_genome` KHÔNG nằm trong `Universe::$fillable`
            //      (kiểm chứng: `isFillable('kernel_genome') === false`), nên mass assignment
            //      lặng lẽ vứt khoá đó đi. Lỗi (1) là lỗi TIỀM ẨN — nó tự bật ngay khi ai
            //      đó thêm `kernel_genome` vào `$fillable` vì một lý do không liên quan.
            //
            // Axiom về đúng cột axiom của vũ trụ. Gán tường minh vì `axioms` cũng nằm
            // ngoài `$fillable`. `UniverseDetailResource` và `GetOmenContextAction` đọc cột
            // này và tới giờ vẫn luôn thấy rỗng với mọi vũ trụ tạo qua đường genesis.
            $universe->axioms = $data['axioms'] ?? [];
            $universe->save();

            // `kernel_genome` CỐ Ý để trống, không thay bằng một hằng genome ở đây. Cột
            // rỗng nghĩa là "dùng mặc định của kernel": `EngineDriver::prepareWorldConfig`
            // gửi `genome => null`, `GrpcRequestBuilder` bỏ qua message genome, và cả hai
            // transport phía Rust rơi về `KernelGenome::default()` — tức CHÍNH genome đã
            // hiệu chuẩn, theo đúng quyết định "khoá thiếu = giá trị đã hiệu chuẩn".
            // `KernelMutationService::ensureGenome()` sẽ vật chất hoá nó khi vũ trụ đi qua
            // pipeline spawn. Không import hằng đó vào đây: WorldOS→Simulation là coupling
            // chéo module mà `ModuleBoundaryTest` chốt ratchet, và app/Contracts/ chưa có
            // interface genome — dựng một cái chỉ để tránh dòng này là thừa.

            return $universe;
        });
    }
}
