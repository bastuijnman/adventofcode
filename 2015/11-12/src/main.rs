use std::env;

fn increment(input: String) -> String {
    let mut chars: Vec<u8> = input.chars().map(|c| c as u8).collect();

    // Run increment for previous chars where needed
    for i in (0..chars.len()).rev() {
        // Always increment the last value
        chars[i] += 1;

        // If the current char goes above `z` in the ascii table go back to `a`
        if chars[i] > 122 {
            chars[i] = 97;

            // If this occurs at the first letter we need to append to the end.
            if i == 0 {
                chars.push(97);
            }
        } else {
            // We encountered a letter below `z` which we could increment so we can break the loop
            break;
        }
    }

    chars.iter().map(|c| *c as char).collect()
}

fn validate(input: String) -> bool {
    let chars: Vec<u8> = input.chars().map(|c| c as u8).collect();

    // Whithout 3 chars none of the rules can pass
    if chars.len() < 3 {
        return false;
    }

    // Deny passwords that contain invalid characters
    if chars.contains(&('i' as u8)) || chars.contains(&('o' as u8)) || chars.contains(&('l' as u8))
    {
        return false;
    }

    // Check for at least 3 incremental chars
    let mut second_rule = false;
    for i in 0..chars.len() - 2 {
        if chars[i] + 1 == chars[i + 1] && chars[i + 1] + 1 == chars[i + 2] {
            second_rule = true;
        }
    }
    if !second_rule {
        return false;
    }

    // Check for non-overlapping pairs
    let mut third_rule = 0;
    let mut found_indices: Vec<usize> = Vec::new();
    for i in 0..chars.len() - 1 {
        if chars[i] == chars[i + 1]
            && !found_indices.contains(&i)
            && !found_indices.contains(&(i + 1))
        {
            found_indices.push(i);
            found_indices.push(i + 1);
            third_rule += 1;
        }
    }

    if third_rule < 2 {
        return false;
    }

    true
}

fn main() {
    let mut input = env::args().nth(1).unwrap_or("a".to_string()).to_string();

    println!(
        "By default this runs with input 'a'. To run with your input run: cargo run <input>\n"
    );

    // Make sure we increment at least one time from the input
    input = increment(input);
    while !validate(input.clone()) {
        input = increment(input);
    }
    println!("Answer: {}", input);
}
