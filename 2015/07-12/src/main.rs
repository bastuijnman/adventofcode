use regex::{Captures, Regex};
use std::{collections::HashMap, env, fs::read_to_string};

fn run_wires(b_value: Option<u16>) -> u16 {
    // Grab first argument (after binary) as file name and read into string
    let contents: String = read_to_string(env::args().nth(1).unwrap()).unwrap();

    // Some garbage regexes to grab values. The signal regex grabs all values that get
    // set initially
    let signals_regex = Regex::new(r"(?um)^(?P<value>[0-9]+) -> (?P<wire>[a-z]+)$").unwrap();
    let op_regex = Regex::new(
        r"(?P<first>[a-z0-9]*) *(?P<op>NOT|LSHIFT|AND|OR|RSHIFT) (?P<second>[a-z0-9]*) -> (?P<wire>[a-z]+)",
    )
    .unwrap();

    // Straight passthroughs (a -> b) don't get handled through the op_regex so we need to
    // check for those separately.
    let passthrough_regex = Regex::new(
        r"^(?P<first>(nevermatch)*)(?P<op>(nevermatch)*)(?P<second>[a-z]+) -> (?P<wire>[a-z]+)$",
    )
    .unwrap();
    let is_numerical = Regex::new(r"^[0-9]+$").unwrap();

    // Store the initial values
    let mut values: HashMap<&str, u16> = signals_regex
        .captures_iter(contents.as_str())
        .map(|captures| {
            let value = captures
                .name("value")
                .unwrap()
                .as_str()
                .parse::<u16>()
                .unwrap();
            (captures.name("wire").unwrap().as_str(), value)
        })
        .collect();

    // In case we have a value for b (part two) set it in the map.
    if b_value.is_some() {
        values.insert("b", b_value.unwrap());
    }

    // Map all operations, and store the captures (really this should just be an array or it's own
    // struct
    let operations: Vec<Captures> = contents
        .lines()
        .filter(|line| !signals_regex.is_match(line))
        .map(|line| {
            if passthrough_regex.is_match(line) {
                return passthrough_regex.captures(line).unwrap();
            }
            op_regex.captures(line).unwrap()
        })
        .collect();

    // Just keep performing operations until we get to the value of a
    while !values.contains_key("a") {
        for operation in &operations {
            let wire = &operation.name("wire").unwrap().as_str();

            // Skip if we already stored the value of the operation
            if values.contains_key(wire) {
                continue;
            }

            // Skip if we require input that does not exist yet
            let first = &operation.name("first").unwrap().as_str();
            let second = &operation.name("second").unwrap().as_str();
            if (*first != "" && !is_numerical.is_match(first) && !values.contains_key(first))
                || (!is_numerical.is_match(second) && !values.contains_key(second))
            {
                continue;
            }

            // At this point we know that the value is either numerical or already
            // in our values map so we can safely unwrap. The first value can be
            // empty in the case of a NOT operation, in which case we just count it
            // as 0 (it's not used in that operation anyway).
            let first_value: u16 = if is_numerical.is_match(first) {
                first.parse::<u16>().unwrap()
            } else if *first == "" {
                0
            } else {
                *values.get(first).unwrap()
            };

            let second_value = if is_numerical.is_match(second) {
                second.parse::<u16>().unwrap()
            } else {
                *values.get(second).unwrap()
            };

            // Grab & perform the actual operation. When not present it just counts
            // as a passthrough (i.e. a -> b)
            let op = &operation.name("op").unwrap().as_str();
            values.insert(
                wire,
                match *op {
                    "AND" => first_value & second_value,
                    "OR" => first_value | second_value,
                    "LSHIFT" => first_value << second_value,
                    "RSHIFT" => first_value >> second_value,
                    "NOT" => !second_value,
                    "" => second_value,
                    _ => panic!("unknown operation"),
                },
            );
        }
    }

    return *values.get("a").unwrap();
}

fn main() {
    let part_one = run_wires(None);
    let part_two = run_wires(Some(part_one));

    println!("Answer part one: {}", part_one);
    println!("Answer part two: {}", part_two);
}
