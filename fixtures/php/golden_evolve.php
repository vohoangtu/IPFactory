<?php
declare(strict_types=1);

/**
 * Chạy class PHP thật cho RNG, mean-field và tick tổ chức.
 * CognitiveDynamicsEngine::mapTraitToField đọc aggressionField/rationalField/spiritualField/conformityField,
 * nhưng SocialField chỉ có powerField/knowledgeField/meaningField/belongingField, nên gọi engine đó sẽ lỗi.
 * Script này map đúng tên field đang có. mt_rand (life event, cult, rebel, tên tự phát) không được gọi.
 * calculateFriction/determineStatus chép từ DiplomaticResonanceEngine vì class đó cần repository Laravel.
 * SimulationRng::nextFloat trả 0 trên PHP 8. Rust không bắt chước lỗi đó: nhiễu dùng SplitMix 64-bit.
 * Khóa php_next_float_bug ghi lại lỗi. Trait trong JSON là đầu ra của class PHP bị lỗi, không phải oracle của Rust.
 */

use App\Modules\Institutions\Entities\InstitutionalEntity;
use App\Modules\Intelligence\Domain\Rng\SimulationRng;
use App\Modules\Intelligence\Domain\Society\SocialField;
use App\Modules\Intelligence\Domain\Society\SocialFieldCalculator;
use App\Modules\Intelligence\Entities\ActorState;

require_once dirname(__DIR__, 2) . '/backend/app/Modules/Intelligence/Domain/Rng/SimulationRng.php';
require_once dirname(__DIR__, 2) . '/backend/app/Modules/Intelligence/Entities/ActorState.php';
require_once dirname(__DIR__, 2) . '/backend/app/Modules/Intelligence/Domain/Society/SocialField.php';
require_once dirname(__DIR__, 2) . '/backend/app/Modules/Intelligence/Domain/Society/SocialFieldCalculator.php';
require_once dirname(__DIR__, 2) . '/backend/app/Modules/Institutions/Entities/InstitutionalEntity.php';

function field_for(string $trait, SocialField $field): float {
    return match ($trait) {
        'Dominance', 'Vengeance', 'Coercion' => $field->powerField,
        'Curiosity', 'Pragmatism', 'Ambition' => $field->knowledgeField,
        'Hope', 'Dogmatism', 'Fear', 'Grief' => $field->meaningField,
        'Conformity', 'Solidarity', 'Loyalty', 'Empathy', 'Pride', 'Shame' => $field->belongingField,
        default => 0.5,
    };
}

function evolve_traits(array $traits, SocialField $field, int $seed, int $tick, int $actorId): array {
    $rng = new SimulationRng($seed, $tick, $actorId);
    $next = [];
    foreach ($traits as $key => $val) {
        $target = field_for($key, $field);
        $pull = ($target - $val) * 0.02;
        $damping = ($val ** 2) * 0.05;
        $noise = ($rng->nextFloat() * 2 - 1) * 0.01;
        $next[$key] = max(0.0, min(1.0, $val + $pull - $damping + $noise));
    }
    return $next;
}

function friction(array $a, array $b): float {
    $keys = array_unique(array_merge(array_keys($a), array_keys($b)));
    $dist = 0.0;
    foreach ($keys as $key) {
        $dist += (($a[$key] ?? 0.5) - ($b[$key] ?? 0.5)) ** 2;
    }
    return min(1.0, sqrt($dist) / 1.5);
}

function status_of(float $friction): string {
    if ($friction > 0.85) return 'WAR';
    if ($friction > 0.7) return 'HOSTILE';
    if ($friction < 0.2) return 'ALLIANCE';
    if ($friction < 0.4) return 'FRIENDLY';
    return 'NEUTRAL';
}

$actors = [
    new ActorState(1, 1, 'Ada', 'sage', ['Dominance' => 0.2, 'Curiosity' => 0.4]),
    new ActorState(2, 1, 'Bea', 'guard', ['Dominance' => 0.8, 'Curiosity' => 0.1]),
];
$field = (new SocialFieldCalculator())->calculate($actors);
$seed = 42;
$tick = 3;
$evolved = [];
foreach ($actors as $actor) {
    $evolved[] = [
        'id' => $actor->id,
        'traits' => evolve_traits($actor->traits, $field, $seed, $tick, (int) $actor->id),
    ];
}
$inst = new InstitutionalEntity(
    id: 1,
    universeId: 1,
    name: 'Harbor Guild',
    entityType: 'CIVILIZATION',
    ideologyVector: ['myth' => 0.8],
    influenceMap: ['1' => 0.2],
    orgCapacity: 15.0,
    institutionalMemory: 0.5,
);
$inst->tick([['id' => 1, 'culture' => ['myth' => 0.9]]]);
$fric = friction(['myth' => 0.9], ['myth' => 0.1]);
$edge = 1.0 - abs($evolved[0]['traits']['Dominance'] - $evolved[1]['traits']['Dominance']);

$bug = (new SimulationRng(42, 3, 1))->nextFloat();
echo json_encode([
    'note' => 'trait numbers below come from the broken PHP SimulationRng; Rust uses 64-bit SplitMix instead',
    'php_next_float_bug' => $bug,
    'social_field' => [
        'power' => $field->powerField,
        'knowledge' => $field->knowledgeField,
        'meaning' => $field->meaningField,
        'belonging' => $field->belongingField,
    ],
    'actors' => $evolved,
    'institution' => [
        'org_capacity' => $inst->orgCapacity,
        'institutional_memory' => $inst->institutionalMemory,
        'influence' => $inst->influenceMap[1] ?? $inst->influenceMap['1'],
    ],
    'diplomacy' => ['friction' => $fric, 'status' => status_of($fric)],
    'relationship' => ['source' => 1, 'target' => 2, 'weight' => $edge],
], JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE), "\n";
