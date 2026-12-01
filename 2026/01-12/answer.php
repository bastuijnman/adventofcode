<?php

function count_ids(array $arr): array {
    return array_reduce($arr, function (array $acc, int $value) {
        if (!array_key_exists($value, $acc)) {
            $acc[$value] = 0;
        } 
        $acc[$value]++;
        return $acc;
    }, []);
}

function product_ids(array $arr): int {
    return $arr
        |> array_keys(...)
        |> (fn ($arr) => array_slice($arr, 0, 3))
        |> array_product(...); 
}

$input = file_get_contents($argv[1]);
$ids = $input
    |> (fn ($str) => explode("\n", $str))
    |> (fn ($arr) => array_slice($arr, 0, sizeof($arr) - 1)) // input always ends on a newline 
    |> (fn ($arr) => array_map(fn ($str): int => (int)$str, $arr))
    |> count_ids(...);

arsort($ids, SORT_NUMERIC);
$part_one = product_ids($ids);

asort($ids, SORT_NUMERIC);
$part_two = product_ids($ids); 

echo sprintf("Answer part one: %d\n", $part_one);
echo sprintf("Answer part two: %d\n", $part_two);
