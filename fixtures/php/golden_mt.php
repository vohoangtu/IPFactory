<?php
declare(strict_types=1);

/**
 * Golden của các nhánh mt_rand. mt_srand(42) làm MT19937 xác định trên PHP 8.
 * Thứ tự: life 1..100, tên 100..999, giai cấp 1..100, 18 trait 0..100, skip 0..10,
 * rebel 0..5, cult 0..5, leader 0..5.
 */

mt_srand(42);
$life = mt_rand(1, 100);
$name = mt_rand(100, 999);
$class = mt_rand(1, 100);
$traits = [];
for ($i = 0; $i < 18; $i++) {
    $traits[] = mt_rand(0, 100) / 100;
}
$skip = mt_rand(0, 10);
$rebel = mt_rand(0, 5);
$cult = mt_rand(0, 5);
$leader = mt_rand(0, 5);
mt_srand(42);
$raw = mt_rand();

echo json_encode([
    'life_roll' => $life,
    'life_event' => $life > 90,
    'name_roll' => $name,
    'class_roll' => $class,
    'social_class' => $class > 80 ? 'citizen' : 'serf',
    'traits' => $traits,
    'skip_roll' => $skip,
    'skip_spawn' => $skip > 3,
    'rebel_roll' => $rebel,
    'rebel' => $rebel === 0,
    'cult_roll' => $cult,
    'cult' => $cult === 0,
    'leader_roll' => $leader,
    'leader' => $leader === 0,
    'raw31' => $raw,
], JSON_PRETTY_PRINT), "\n";
