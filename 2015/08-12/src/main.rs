use regex::{Captures, Regex};
use std::{env, fs::read_to_string};

fn unescape(str: &str) -> String {
    let re = Regex::new(r"\\x([a-f0-9]{2})").unwrap();
    let unescaped_without_ascii = str.replace("\\\"", "\"").replace("\\\\", "\\").to_string();
    return re
        .replace_all(&unescaped_without_ascii, |_: &Captures| "_".to_string())
        .to_string();
}

fn escape(str: &str) -> String {
    str.replace("\\", "\\\\").replace("\"", "\\\"").to_string()
}

fn main() {
    let contents: String = read_to_string(env::args().nth(1).unwrap()).unwrap();

    let part_one: usize = contents
        .lines()
        .map(|line| line.len() - (unescape(line).len() - 2))
        .sum();

    let part_two: usize = contents
        .lines()
        .map(|line| (escape(line).len() + 2) - line.len())
        .sum();

    println!("Answer part one: {:?}", part_one);
    println!("Answer part two: {:?}", part_two);
}
