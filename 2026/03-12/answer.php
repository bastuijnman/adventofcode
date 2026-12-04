<?php

require_once 'vendor/autoload.php';

use App\Solver;

$solver = new Solver();
$squares = $solver->count_squares(trim(file_get_contents($argv[1])));
$rotated = $solver->count_rotated(trim(file_get_contents($argv[1])));

echo sprintf("Answer part one: %d\n", $squares);
echo sprintf("Answer part two: %d\n", $rotated);

