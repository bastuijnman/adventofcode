use regex::Regex;
use std::{env, fs::read_to_string};

#[derive(Debug)]
struct Entry {
    from: String,
    to: String,
    distance: u32,
}

fn main() {
    // Grab first argument (after binary) as file name and read into string
    let contents: String = read_to_string(env::args().nth(1).unwrap()).unwrap();
    let re =
        Regex::new(r"(?P<from>[a-zA-Z]+) to (?P<to>[a-z-A-Z]+) = (?P<distance>[0-9]+)").unwrap();
    let locations_re = Regex::new(r"([a-zA-Z]+)").unwrap();

    // List all locations
    let entries: Vec<Entry> = contents
        .lines()
        .map(|line| {
            let captures = re.captures(line).unwrap();

            return Entry {
                from: captures.name("from").unwrap().as_str().into(),
                to: captures.name("to").unwrap().as_str().into(),
                distance: captures.name("distance").unwrap().as_str().parse().unwrap(),
            };
        })
        .collect();

    // Capture all unique locations
    let mut locations: Vec<&str> = locations_re
        .captures_iter(contents.as_str())
        .map(|e| e.get(0).unwrap().as_str())
        .filter(|e| *e != "to")
        .collect();

    locations.sort();
    locations.dedup();

    // Calculate factorials upfront so we don't have to do that in the loop
    let total = locations.len();
    let mut factorials = vec![1u64; total + 1];
    for k in 1..=total {
        factorials[k] = factorials[k - 1] * k as u64;
    }

    // Loop through all possible combinations
    let mut shortest_distance: u32 = u32::MAX;
    let mut longest_distance: u32 = 0;
    for i in 0..factorials[total] {
        let mut remaining_entries = locations.clone();
        let mut rest = i;

        let mut route = Vec::with_capacity(total); // Our current route to be constructed
        let mut distance: u32 = 0; // Stores the distance of the current route

        // Calculate every position in the route
        for j in 0..total {
            let divisor = factorials[total - 1 - j];
            let index = (rest / divisor) as usize;
            rest %= divisor;
            route.push(remaining_entries.remove(index));
        }

        // Calculate the distance of the route
        for j in 1..total {
            distance += find_distance(&entries, route[j - 1], route[j]).unwrap();
        }

        if distance < shortest_distance {
            shortest_distance = distance;
        }
        if distance > longest_distance {
            longest_distance = distance;
        }
    }

    println!("Answer part one: {}", shortest_distance);
    println!("Answer part two: {}", longest_distance);
}

// Could improve this with a hashmap and ordering the keys, but eh ¯\_(ツ)_/¯
fn find_distance(entries: &Vec<Entry>, a: &str, b: &str) -> Option<u32> {
    for entry in entries {
        if (entry.from == a && entry.to == b) || (entry.from == b && entry.to == a) {
            return Some(entry.distance);
        }
    }
    None
}
