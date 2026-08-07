<?php

namespace App\Modules\Simulation\Core\Supervisor;

use App\Modules\Simulation\Core\Contracts\SnapshotArchiveInterface;
use App\Modules\Simulation\Core\EngineRegistry;
use App\Modules\Simulation\Core\Support\SnapshotLoader;
use App\Modules\Simulation\Models\UniverseSnapshot;
use App\Modules\Simulation\Repositories\UniverseSnapshotRepository;
use App\Modules\Simulation\Services\Cosmology\SimulationClock;
use App\Modules\World\Models\Universe;

/**
 * Persists or creates virtual snapshot after each tick.
 */
final class SnapshotManager
{
    /**
     * Phiên bản ngữ nghĩa của state_vector/metrics.
     * 1 = trước P3 (civ_fields bị nhân FIELD_PRESERVATION_RATE, attractor đo theo ID zone)
     * 2 = sau P3 (civ_fields là đại lượng phái sinh thuần, attractor đo bằng BFS)
     * 3 = sau P2 (entropy có sink vô điều kiện. Trước đó mọi zone ghim ở trần 1.0 từ
     *     ~tick 330; giờ nó giữ thấp ~1000 tick rồi phần lớn thế giới CHUYỂN PHA lên
     *     trần 0.93–0.97 (đo 2026-08-07: 8/10 seed), một số ít đi ngược về ~0.02).
     *     Biểu đồ bắc qua ranh giới này có bậc nhảy.
     */
    public const SCHEMA_VERSION = 3;

    public function __construct(
        private readonly UniverseSnapshotRepository $snapshots,
        private readonly SnapshotLoader $snapshotLoader,
        private readonly EngineRegistry $engineRegistry,
        private readonly SnapshotArchiveInterface $snapshotArchive,
        private readonly SimulationClock $clock,
    ) {
    }

    public function persistOrVirtual(Universe $universe, array $snapshotData, float $tickDurationMsPerTick, ?array $engineManifest = null): UniverseSnapshot
    {
        $interval = (int) ($universe->world->snapshot_interval ?? 1);
        $shouldSave = ((int) ($snapshotData['tick'] ?? 0) % $interval === 0) || ((int) ($snapshotData['tick'] ?? 0) === 0);

        if ($shouldSave) {
            $saved = $this->saveSnapshot($universe, $snapshotData, $tickDurationMsPerTick, $engineManifest);
            $this->snapshotArchive->archive($universe, $saved);

            return $saved;
        }

        return $this->makeVirtualSnapshot($universe, $snapshotData, $tickDurationMsPerTick, $engineManifest);
    }

    private function saveSnapshot(Universe $universe, array $snapshot, ?float $tickDurationMs = null, ?array $engineManifest = null): UniverseSnapshot
    {
        $stateVector = is_string($snapshot['state_vector'] ?? null)
            ? json_decode($snapshot['state_vector'], true) ?? []
            : ($snapshot['state_vector'] ?? []);

        $metrics = is_string($snapshot['metrics'] ?? null)
            ? json_decode($snapshot['metrics'], true) ?? []
            : ($snapshot['metrics'] ?? []);

        $metrics['sci'] = $snapshot['sci'] ?? null;
        $metrics['instability_gradient'] = $snapshot['instability_gradient'] ?? null;
        if ($tickDurationMs !== null) {
            $metrics['tick_duration_ms'] = round($tickDurationMs, 2);
        }
        if (is_array($engineManifest)) {
            $metrics['engine_manifest'] = $engineManifest;
        }

        $tick = (int) ($snapshot['tick'] ?? 0);
        $metrics['cycle'] = (int) floor($tick / SimulationClock::TICKS_PER_CYCLE);
        $metrics['epoch'] = (int) floor($tick / SimulationClock::TICKS_PER_EPOCH);
        $metrics['active_phases'] = $this->clock->getEligiblePhases($tick);
        $metrics['is_macro_tick'] = ($tick % SimulationClock::TICKS_PER_CYCLE === 0);
        $metrics['schema_version'] = self::SCHEMA_VERSION;

        return $this->snapshots->save($universe, [
            'tick' => $snapshot['tick'],
            'schema_version' => self::SCHEMA_VERSION,
            'state_vector' => $stateVector,
            'entropy' => $snapshot['entropy'] ?? null,
            'stability_index' => $snapshot['stability_index'] ?? null,
            'metrics' => $metrics,
        ]);
    }

    private function makeVirtualSnapshot(Universe $universe, array $snapshotData, ?float $tickDurationMs = null, ?array $engineManifest = null): UniverseSnapshot
    {
        $stateVector = is_string($snapshotData['state_vector'] ?? null)
            ? json_decode($snapshotData['state_vector'], true) ?? []
            : ($snapshotData['state_vector'] ?? []);
        $metrics = is_string($snapshotData['metrics'] ?? null)
            ? json_decode($snapshotData['metrics'], true) ?? []
            : ($snapshotData['metrics'] ?? []);
        $metrics['sci'] = $snapshotData['sci'] ?? null;
        $metrics['instability_gradient'] = $snapshotData['instability_gradient'] ?? null;
        if ($tickDurationMs !== null) {
            $metrics['tick_duration_ms'] = round($tickDurationMs, 2);
        }
        if (is_array($engineManifest)) {
            $metrics['engine_manifest'] = $engineManifest;
        }

        $tick = (int) ($snapshotData['tick'] ?? 0);
        $metrics['cycle'] = (int) floor($tick / SimulationClock::TICKS_PER_CYCLE);
        $metrics['epoch'] = (int) floor($tick / SimulationClock::TICKS_PER_EPOCH);
        $metrics['active_phases'] = $this->clock->getEligiblePhases($tick);
        $metrics['is_macro_tick'] = ($tick % SimulationClock::TICKS_PER_CYCLE === 0);
        $metrics['schema_version'] = self::SCHEMA_VERSION;

        $snap = new UniverseSnapshot([
            'universe_id' => $universe->id,
            'tick' => $snapshotData['tick'],
            'schema_version' => self::SCHEMA_VERSION,
            'state_vector' => $stateVector,
            'entropy' => $snapshotData['entropy'] ?? null,
            'stability_index' => $snapshotData['stability_index'] ?? null,
            'metrics' => $metrics,
        ]);
        $snap->setRelation('universe', $universe);

        return $snap;
    }
}
