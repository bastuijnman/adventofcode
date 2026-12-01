use std::env;

fn sequence(input: String) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut prev = chars[0];
    let mut count = 0;
    let mut result: String = "".to_string();
    for c in 0..chars.len() {
        if chars[c] != prev {
            result.push_str(format!("{}{}", count, prev).as_str());
            count = 0;
        }
        prev = chars[c];
        count += 1;

        // Make sure we alwauys catch the last group as well.
        if c + 1 == chars.len() {
            result.push_str(format!("{}{}", count, prev).as_str());
        }
    }

    return result;
}

fn main() {
    // Some help since this does not follow the standard input
    println!(
        "By default this runs with input: 1 and iterations 40, run the command like: cargo run <input> <iterations> to get your result\n"
    );

    // Provide some defaults for the arguments
    let mut answer: String = env::args().nth(1).unwrap_or("11".to_string());
    let iterations: usize = env::args()
        .nth(2)
        .unwrap_or("40".to_string())
        .parse::<usize>()
        .unwrap();

    for _ in 0..iterations {
        answer = sequence(answer);
    }

    println!("Answer: {}", answer.len());
}
