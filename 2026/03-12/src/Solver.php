<?php

namespace App;

class Solver {

    protected int $size = 5;

    /**
     * @return string[][]
     */
    protected function parse(string $input): array
    {
        return $input
            |> (fn ($string) => explode("\n", $string))
            |> (fn ($arr) => array_map('str_split', $arr)); 
    }
    /**
     * @return array<int,int>[]
     * @param array<int,mixed> $grid
     */
    protected function get_tree_indexes(array $grid): array
    {
        $locations = [];
        for ($y = 0; $y < $this->size; $y++) {
            for ($x = 0; $x < $this->size; $x++) {
                if ($grid[$y][$x] === '#') {
                    $locations[] = [$y, $x]; 
                }
            }
        }
        return $locations;
    }

    protected function is_valid_coordinate(array $coordinate) : bool {
        [$y, $x] = $coordinate;
        return $y >= 0 && $y < $this->size && $x >= 0 && $x < $this->size;
    }

    public function count_rotated(string $input):int 
    {
        $this->size = strpos($input, "\n");
        $grid = $this->parse($input);

        $count = 0;
        $trees = $this->get_tree_indexes($grid);
        $found = [];

        foreach ($trees as $firstKey => $first) {
            foreach ($trees as $secondKey => $second) {
                if ($firstKey === $secondKey) {
                    continue;
                }

                [$y1, $x1] = $first;
                [$y2, $x2] = $second;
                
                // Calculate vector and rotate 90 degrees 
                $v = [$second[1] - $first[1], -($second[0] - $first[0])];
                [$y3, $x3] = [$second[0] + $v[0], $second[1] + $v[1]];
                if (!$this->is_valid_coordinate([$y3, $x3]) || $grid[$y3][$x3] !== '#') {
                    continue;
                }

                // Rotate vector again
                $v = [$v[1], -$v[0]];
                [$y4, $x4] = [$y3 + $v[0], $x3 + $v[1]];
                if (!$this->is_valid_coordinate([$y4, $x4]) || $grid[$y4][$x4] !== '#') {
                    continue;
                }

                // Rotate vector to check if we end up at first position again
                $v = [$v[1], -$v[0]];
                if ($y4+$v[0] === $y1 && $x4+$v[1] === $x1) {
                    $count++;
                }

            }
        }

        // The four corners of a square as origin would all result in valid squares, so divide by
        // four for the actual result.
        return $count / 4;
    }

    public function count_squares(string $input): int
    {
        $this->size = strpos($input, "\n");
        $grid = $this->parse($input);

        $count = 0;
        $trees = $this->get_tree_indexes($grid);

        foreach ($trees as $tree) {
            [$y, $x] = $tree;
            $end = min($this->size - $x, $this->size - $y);

            for ($offset = 1; $offset < $end; $offset++) {

                // Found a tree at a diagonal line, check other points
                if ($grid[$y+$offset][$x+$offset] === '#'&& $grid[$y+$offset][$x] === '#' && $grid[$y][$x+$offset] === '#') {
                    $count++;
                }
            }
        }
        return $count;
    }

    public function rotate(string $string): void
    {
    }

}
