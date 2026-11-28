import Data.List

-- Filters for part one
vwls :: String -> Bool
vwls i = length (intersect i "aeiou") >= 3 

grp :: String -> Bool
grp i = length (filter ((>= 2) . length) (group i)) > 0

prs :: String -> Bool
prs i = length (intersect ["ab", "cd", "pq", "xy"] (zipWith (\a b -> [a,b]) i (tail i))) == 0

-- Filters for part two
spr :: String -> Bool
spr i = length ( filter (\e -> head e == last e) (zipWith3 (\a b c -> [a,b,c]) i (drop 1 i) (drop 2 i)) ) > 0

pairTwice :: String -> Bool
pairTwice (a:b:rest) = [a,b] `isInfixOf` rest || pairTwice (b:rest)
pairTwice _          = False

main = do
    contents <- readFile "input.txt"
    putStrLn $ "Answer part one: " ++ show (length $ filter prs $ filter grp $ filter vwls $ lines contents)
    putStrLn $ "Answer part two: " ++ show (length $ filter spr $ filter pairTwice $ lines contents)
