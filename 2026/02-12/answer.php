<?php


class Solver {

    // Provide waypoints as a map of the name + "index" which is a faster lookup
    // when checking the distance. 
    protected const WAYPOINTS = ['r' => 0, 'o' => 1, 'y' => 2, 'g' => 3, 'b' => 4, 'v' => 5];

    public function distance(string $origin, string $destination): int 
    {
        $distance = self::WAYPOINTS[$destination] - self::WAYPOINTS[$origin];
        return $distance > 0 ? $distance : $distance + sizeof(self::WAYPOINTS);
    }
    
    public function path_distance(string $input): int
    {
        // Make sure we start at 'r'
        $path = ['r', ...str_split($input)];

        // Add distance between the current and next waypoint
        $distance = 0;
        for ($i = 0; $i < sizeof($path) - 1; $i++) {
            $distance += $this->distance($path[$i], $path[$i+1]);
        }
        return $distance;
    }

    public function largest_path(string $input): int {

        // Get the amount per waypoint
        $remaining = array_count_values(str_split($input));

        // Starting point
        $prev = 'r';
        $distance = 0;

        // Just keep looping until we have no entries in the path left
        while (array_sum($remaining) > 0) {

            // Calculate distsances for each of the still available waypoints
            $distances = array_map(fn ($destination) => $this->distance($prev, $destination), array_keys($remaining));
            $distances = array_combine(array_keys($remaining), $distances);

            // Sort them by distance and grab first (largest distance)
            arsort($distances);
            $destination = array_key_first($distances);

            // Add distance and deduct from the remaining waypoints
            // set the previous so we can recalculate distance in the
            // next loop
            $distance += $distances[$destination];
            $remaining[$destination] -= 1;
            $prev = $destination;

            // Remove the waypoint type if there are none left
            if ($remaining[$destination] == 0) {
                unset($remaining[$destination]);
            }
        } 

        return $distance;
    }
}

$input = str_ends_with($argv[1], '.txt') ? trim(file_get_contents($argv[1])) : $argv[1];
$solver = new Solver();

echo sprintf("Answer part one: %d\n", $solver->path_distance($input));
echo sprintf("Answer part two: %d\n", $solver->largest_path($input));
