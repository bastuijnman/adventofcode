use regex::Regex;
use std::{env, fs::read_to_string};

const OPERATION_TOGGLE: &str = "toggle";
const OPERATION_TURN_OFF: &str = "turn off";
const OPERATION_TURN_ON: &str = "turn on";

const ROW_LENGTH: usize = 1000;

fn main() {
    // Grab first argument (after binary) as file name and read into string
    let contents: String = read_to_string(env::args().nth(1).unwrap()).unwrap();

    let parse_line =
        Regex::new(r"(toggle|turn on|turn off) (\d+),(\d+) through (\d+),(\d+)\n").unwrap();
    let mut grid: [bool; ROW_LENGTH * ROW_LENGTH] = [false; ROW_LENGTH * ROW_LENGTH];
    let mut brightness: [u32; ROW_LENGTH * ROW_LENGTH] = [0; ROW_LENGTH * ROW_LENGTH];

    for (_, [operation, start_x_str, start_y_str, end_x_str, end_y_str]) in
        parse_line.captures_iter(&contents).map(|c| c.extract())
    {
        let [start_x, start_y, end_x, end_y]: [usize; 4] =
            [start_x_str, start_y_str, end_x_str, end_y_str].map(|s| s.parse().unwrap());

        for y in start_y..=end_y {
            for x in start_x..=end_x {
                let index = y * ROW_LENGTH + x;
                match operation {
                    OPERATION_TURN_ON => {
                        grid[index] = true;
                        brightness[index] = brightness[index] + 1;
                    }
                    OPERATION_TURN_OFF => {
                        grid[index] = false;
                        brightness[index] = if brightness[index] > 0 {
                            brightness[index] - 1
                        } else {
                            0
                        };
                    }
                    OPERATION_TOGGLE => {
                        grid[index] = !grid[index];
                        brightness[index] = brightness[index] + 2;
                    }
                    _ => panic!("Unsupported operation"),
                };
            }
        }
    }

    println!(
        "Answer part 1: {}",
        grid.iter().fold(0, |acc, e| acc + *e as u32)
    );

    println!("Answer part 2: {}", brightness.iter().sum::<u32>());
}
