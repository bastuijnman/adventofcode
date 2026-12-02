<?php

namespace Tests\Benchmark;

use App\Solver;

class SolverBenchmark
{
    /**
     * @Revs(1000)
     * @Iterations(5)
     */
    public function benchDistance(): void
    {
        $solver = new Solver();
        $solver->path_distance('roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv');
    }

    /**
     * @Revs(1000)
     * @Iterations(5)
     */
    public function benchLargestPath(): void
    {   
        $solver = new Solver();
        $solver->largest_path('roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv');
    }
}
