import fs from 'fs/promises';

type Point = [number, number];
type Pair = [Point, Point];

const area = (pair: Pair): number => {
    const x = Math.abs(pair[0][0] - pair[1][0]);
    const y = Math.abs(pair[0][1] - pair[1][1]);
    return (x + 1) * (y + 1);
}

const inLineRange = (point: Point, pair: Pair): boolean => {
    return point[0] >= pair[0][0] && point[0] <= pair[1][0] && point[1] >= pair[0][1] && point[1] <= pair[1][1];
}

const inShape = (shape: Pair[], point: Point): boolean => {
    for (const pair of shape) {
        if (inLineRange(point, pair)) {
            return true;
        }
    }


    return false;
};

const solve = async () => {
    const buffer = await fs.readFile('input.txt');
    const input = buffer.toString().split("\n");
    input.pop();

    const redTiles: Point[] = input.map(line => line.split(",").map(pos => parseInt(pos, 10))) as Point[];
    const redTilePairs: Pair[] = redTiles.flatMap((a) => redTiles.map(b => [a, b])) as Pair[];

    // Get biggest possible square
    const biggestArea = redTilePairs.map(area).sort((a, b) => a - b).pop();
    console.log(`Answer part one: ${biggestArea}`);

    // Construct shape edge lines
    const shapeEdgeLines = redTiles.filter(_ => true).sort((a, b) => {
        if (a[0] === b[0] || a[1] === b[1]) {
            return 1;
        }
        return 0;
    }).map((pos, index, total) => [pos, total[(index + 1 === total.length) ? 0 : index + 1]]) as Pair[];
    console.log(shapeEdgeLines);

    const biggestAreaInsideShape = redTilePairs
        .filter(pair => {
            const points = [
                ...pair,

                // Construct the other 2 (virtual) indices of the square
                [pair[0][0], pair[1][1]],
                [pair[1][0], pair[0][1]]
            ];

            // All points need to be inside the shape
            return points.filter(point => inShape(shapeEdgeLines, point as Point)).length === 4;
        }).map(area).sort((a, b) => a - b).pop();

    console.log(`Answer part two: ${biggestAreaInsideShape}`);
};

solve();
