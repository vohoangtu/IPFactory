<?php
declare(strict_types=1);

/**
 * Trích công thức từ SimulationRng, CognitiveDynamicsEngine, InstitutionalEntity::tick
 * và DiplomaticResonanceEngine. Không gọi mt_rand. SocialField của PHP không có
 * aggressionField; các nhánh match ánh xạ sang power/knowledge/meaning/belonging.
 */

function crc32_ieee(string $data): int {
    return crc32($data) & 0xFFFFFFFF;
}

function rng_floats(int $seed, int $tick, int $actor, int $n): array {
    $state = crc32_ieee("{$seed}:{$tick}:{$actor}") | 0xDEADBEEF;
    $out = [];
    for ($i = 0; $i < $n; $i++) {
        $state = (int) ($state + 0x9E3779B97F4A7C15);
        $z = $state;
        $z = (int) (($z ^ ($z >> 30)) * 0xBF58476D1CE4E5B9);
        $z = (int) (($z ^ ($z >> 27)) * 0x94D049BB133111EB);
        $z = $z ^ ($z >> 31);
        $out[] = ($z & 0x1FFFFFFFFFFFFF) / 9007199254740992;
    }
    return $out;
}

function field_for(string $trait, array $field): float {
    return match ($trait) {
        'Dominance', 'Vengeance', 'Coercion' => $field['power'],
        'Curiosity', 'Pragmatism', 'Ambition' => $field['knowledge'],
        'Hope', 'Dogmatism', 'Fear', 'Grief' => $field['meaning'],
        'Conformity', 'Solidarity', 'Loyalty', 'Empathy', 'Pride', 'Shame' => $field['belonging'],
        default => 0.5,
    };
}

function evolve_traits(array $traits, array $field, int $seed, int $tick, int $actorId): array {
    $rng = rng_floats($seed, $tick, $actorId, count($traits));
    $i = 0;
    $next = [];
    foreach ($traits as $key => $val) {
        $target = field_for($key, $field);
        $pull = ($target - $val) * 0.02;
        $damping = ($val ** 2) * 0.05;
        $noise = ($rng[$i] * 2 - 1) * 0.01;
        $next[$key] = max(0.0, min(1.0, $val + $pull - $damping + $noise));
        $i++;
    }
    return $next;
}

function social_field(array $actors): array {
    $n = count($actors);
    $power = 0.0;
    $knowledge = 0.0;
    $meaning = 0.0;
    $belonging = 0.0;
    foreach ($actors as $traits) {
        $power += ($traits['Dominance'] ?? 0.5) * 0.6 + ($traits['Coercion'] ?? 0.5) * 0.4;
        $knowledge += ($traits['Curiosity'] ?? 0.5);
        $meaning += ($traits['Hope'] ?? 0.5) * 0.7 + (1 - ($traits['Dogmatism'] ?? 0.5)) * 0.3;
        $belonging += ($traits['Solidarity'] ?? 0.5) * 0.4 + ($traits['Conformity'] ?? 0.5) * 0.3 + ($traits['Loyalty'] ?? 0.3);
    }
    return [
        'power' => $power / $n,
        'knowledge' => $knowledge / $n,
        'meaning' => $meaning / $n,
        'belonging' => $belonging / $n,
    ];
}

function alignment(array $ideology, array $culture): float {
    if ($ideology === [] || $culture === []) return 0.5;
    $diff = 0.0;
    $count = 0;
    foreach ($ideology as $key => $val) {
        if (array_key_exists($key, $culture)) {
            $diff += abs($val - $culture[$key]);
            $count++;
        }
    }
    return $count === 0 ? 0.5 : 1.0 - ($diff / $count);
}

function tick_institution(array $inst, array $zones): array {
    $influence = $inst['influence_map'];
    $total = 0.0;
    foreach ($zones as $zone) {
        $id = (string) $zone['id'];
        $current = $influence[$id] ?? 0.0;
        $align = alignment($inst['ideology_vector'], $zone['culture'] ?? []);
        $growth = $align > 0.4 ? 0.02 * $align : -0.01 * (1.0 - $align);
        $influence[$id] = max(0.0, min(1.0, $current + $growth));
        $total += $influence[$id];
    }
    $maintenance = (count($zones) * 0.03) * (1.1 - $inst['institutional_memory']);
    $inst['org_capacity'] = max(0.0, $inst['org_capacity'] + ($total * 0.15) - $maintenance);
    $inst['institutional_memory'] = max(0.1, $inst['institutional_memory'] * 0.999);
    $inst['influence_map'] = $influence;
    return $inst;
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
    ['id' => 1, 'traits' => ['Dominance' => 0.2, 'Curiosity' => 0.4]],
    ['id' => 2, 'traits' => ['Dominance' => 0.8, 'Curiosity' => 0.1]],
];
$field = social_field(array_column($actors, 'traits'));
$seed = 42;
$tick = 3;
$evolved = [];
foreach ($actors as $actor) {
    $evolved[] = [
        'id' => $actor['id'],
        'traits' => evolve_traits($actor['traits'], $field, $seed, $tick, $actor['id']),
    ];
}
$inst = tick_institution([
    'org_capacity' => 15.0,
    'institutional_memory' => 0.5,
    'ideology_vector' => ['myth' => 0.8],
    'influence_map' => ['1' => 0.2],
], [['id' => 1, 'culture' => ['myth' => 0.9]]]);
$fric = friction(['myth' => 0.9], ['myth' => 0.1]);
$edge = 1.0 - abs($evolved[0]['traits']['Dominance'] - $evolved[1]['traits']['Dominance']);

echo json_encode([
    'note' => 'mt_rand paths (life events, rebel spawn, spontaneous names) are excluded',
    'social_field' => $field,
    'actors' => $evolved,
    'institution' => [
        'org_capacity' => $inst['org_capacity'],
        'institutional_memory' => $inst['institutional_memory'],
        'influence' => $inst['influence_map']['1'],
    ],
    'diplomacy' => ['friction' => $fric, 'status' => status_of($fric)],
    'relationship' => ['source' => 1, 'target' => 2, 'weight' => $edge],
], JSON_PRETTY_PRINT | JSON_UNESCAPED_UNICODE), "\n";
