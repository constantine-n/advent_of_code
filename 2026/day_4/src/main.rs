use std::collections::HashSet;
use std::io::{self, Read};
static ILLEGIBLE_COLOR: char = '?';

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    let line = read_one_line_input(&input);

    let pattern = find_pattern(&line);

    println!("{}", chars_to_string(&pattern));
    println!("{}", pattern.len());
}

// edge cases:
// only one color - just this color
// no ? - just repeat what we have
// only ? - any color

fn read_one_line_input(input: &str) -> Vec<char> {
    input.chars().filter(|x| !x.is_ascii_whitespace()).collect()
}

fn find_pattern(line: &[char]) -> Vec<char> {
    let first_char_position = line.into_iter().position(|c| *c != ILLEGIBLE_COLOR);

    println!("line {}", chars_to_string(line));

    match first_char_position {
        Some(first_char_position) => {
            for i in (first_char_position + 1)..line.len() {
                let pattern = &line[0..i];
                // println!("pattern {}", chars_to_string(pattern));
                if is_applicable(line, pattern) {
                    return pattern.iter().map(|e| *e).collect();
                }
            }

            "?".chars().collect()
        }
        None => "?".chars().collect(),
    }
}

fn is_applicable(line: &[char], pattern: &[char]) -> bool {
    let mut working: Vec<char> = pattern.iter().map(|e| *e).collect();
    for i in 0..line.len() {
        // println!("working {}", chars_to_string(&working));
        let pattern_index = i % pattern.len();

        if line[i] == ILLEGIBLE_COLOR {
            continue;
        }

        if working[pattern_index] == ILLEGIBLE_COLOR {
            working[pattern_index] = line[i];
            continue;
        }

        if working[pattern_index] == line[i] {
            continue;
        }

        return false;
    }

    true
}

fn chars_to_string(chars: &[char]) -> String {
    chars.iter().collect()
}
