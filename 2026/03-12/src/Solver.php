<?php

namespace App;

class Solver {

    /**
     * Parse an input string and return the grid.
     *
     * @return string[][]
     */
    protected function parse(string $input): array
    {
        return $input
            |> (fn ($string) => explode("\n", $string))
            |> (fn ($arr) => array_map('str_split', $arr)); 
    }
    /**
     * Get all tree indexes with in the grid.
     *
     * @return array<int,int>[]
     * @param array<int,mixed> $grid
     */
    protected function get_tree_indexes(array $grid): array
    {
        $locations = [];
        $size = sizeof($grid);
        for ($y = 0; $y < $size; $y++) {
            for ($x = 0; $x < $size; $x++) {
                if ($grid[$y][$x] === '#') {
                    $locations[] = [$y, $x]; 
                }
            }
        }
        return $locations;
    }
    /**
     * Check wether a given coordinate is valid for the size of the grid, this so
     * we can protect against out of bound array checks.
     *
     * @param array<int,mixed> $coordinate
     * @param int $size
     * @return bool
     */
    protected function is_valid_coordinate(array $coordinate, int $size) : bool {
        [$y, $x] = $coordinate;
        return $y >= 0 && $y < $size && $x >= 0 && $x < $size;
    }

    /**
     * Count all straight and rotated squares in an input.
     *
     * @param string $input
     * @return int
     */
    public function count_rotated(string $input):int 
    {
        $size = strpos($input, "\n");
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
                
                // Calculate vector and rotate 90 degrees, use that to determine the next position
                // and check if it's a tree.
                $v = [$second[1] - $first[1], -($second[0] - $first[0])];
                [$y3, $x3] = [$second[0] + $v[0], $second[1] + $v[1]];
                if (!$this->is_valid_coordinate([$y3, $x3], $size) || $grid[$y3][$x3] !== '#') {
                    continue;
                }

                // Rotate vector again and perform the same operation/check
                $v = [$v[1], -$v[0]];
                [$y4, $x4] = [$y3 + $v[0], $x3 + $v[1]];
                if (!$this->is_valid_coordinate([$y4, $x4], $size) || $grid[$y4][$x4] !== '#') {
                    continue;
                }

                // Rotate vector one last time to check if we end up at first position again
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

    /**
     * Count the straight squares in an input
     *
     * @param string $input
     * @return int
     */
    public function count_squares(string $input): int
    {
        $size = strpos($input, "\n");
        $grid = $this->parse($input);

        $count = 0;
        $trees = $this->get_tree_indexes($grid, $size);

        foreach ($trees as $tree) {
            [$y, $x] = $tree;
            $end = min($size - $x, $size - $y);

            for ($offset = 1; $offset < $end; $offset++) {

                // Found a tree at a diagonal line, check other points
                if ($grid[$y+$offset][$x+$offset] === '#'&& $grid[$y+$offset][$x] === '#' && $grid[$y][$x+$offset] === '#') {
                    $count++;
                }
            }
        }
        return $count;
    }

}
