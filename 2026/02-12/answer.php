<?php

require_once 'vendor/autoload.php';

use App\Solver;

$input = str_ends_with($argv[1], '.txt') ? trim(file_get_contents($argv[1])) : $argv[1];
$solver = new Solver();

echo sprintf("Answer part one: %d\n", $solver->path_distance($input));
echo sprintf("Answer part two: %d\n", $solver->largest_path($input));
