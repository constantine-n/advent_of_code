use std::collections::HashSet;
use std::io::{self, Read};
static ILLEGIBLE_COLOR: char = '?';

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    // first_part(&input);
    second_part(&input);
}

// edge cases:
// only one color - just this color
// no ? - just repeat what we have
// only ? - any color

fn read_input(input: &str) -> Vec<Vec<char>> {
    input
        .split_whitespace()
        .map(|row| row.chars().collect())
        .collect()
}

fn read_one_line_input(input: &str) -> Vec<char> {
    input.chars().filter(|x| !x.is_ascii_whitespace()).collect()
}

fn first_part(input: &str) {
    let lines = read_input(&input);

    let result: usize = lines.iter().fold(0, |acc, line| {
        let pattern_length = generate_pattern(line).len();

        acc + pattern_length
    });

    println!("result {}", result);
}

fn second_part(input: &str) {
    let line = read_one_line_input(input);
    println!("{}", chars_to_string(&line));
    println!("{}", line.len());

    let result = generate_pattern(&line).len();

    println!("result {}", result);
}

fn apply_instructions(instructions: &[char], length: usize) -> Vec<char> {
    if instructions.is_empty() {
        panic!("Instructions are empty!");
    }

    let mut result: Vec<char> = Vec::new();

    for i in 0..length {
        let instruction_index = i % instructions.len();

        result.push(instructions[instruction_index]);
    }

    result
}

fn validate_instructions(produced: &[char], expected: &[char]) -> bool {
    if produced.len() != expected.len() {
        return false;
    }

    for i in 0..produced.len() {
        if expected[i] == ILLEGIBLE_COLOR {
            continue;
        }

        if expected[i] != produced[i] {
            return false;
        }
    }

    true
}

fn generate_pattern(expected: &[char]) -> Vec<char> {
    match expected.iter().find(|e| **e != ILLEGIBLE_COLOR) {
        None => return "r".chars().collect(),
        _ => (),
    }

    for pattern_length in 1..expected.len() {
        println!("{} {}", pattern_length, expected.len());
        let pattern = generate_pattern_of_length(expected, pattern_length);

        match pattern {
            Some(pattern) => return pattern,
            None => continue,
        }
    }

    expected
        .iter()
        .map(|x| if *x == ILLEGIBLE_COLOR { 'b' } else { *x })
        .collect()
}

fn generate_pattern_of_length(expected: &[char], pattern_length: usize) -> Option<Vec<char>> {
    let available = available_chars(expected);

    let iterator = PatternsIterator {
        current: 0,
        available_chars: available,
        length: pattern_length,
    };

    for pattern in iterator {
        let produced = apply_instructions(&pattern, expected.len());
        if validate_instructions(&produced, expected) {
            return Some(pattern);
        }
    }

    None
}

fn chars_to_string(chars: &[char]) -> String {
    chars.iter().collect()
}

fn available_chars(expected: &[char]) -> Vec<char> {
    let mut set: HashSet<char> = HashSet::new();

    for e in expected {
        set.insert(*e);
    }

    set.remove(&'?');

    set.into_iter().collect()
}

struct PatternsIterator {
    current: usize,
    available_chars: Vec<char>,
    length: usize,
}

impl Iterator for PatternsIterator {
    type Item = Vec<char>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current >= self.max_value() {
            return None;
        }

        let mut result: Vec<char> = (0..self.length).map(|_| '-').collect();

        for i in (0..result.len()) {
            let base = self.available_chars.len();

            let div = base.pow(i as u32);
            if div == 0 {
                panic!("base {} i {}", base, i);
            }
            let value = self.current / div;
            let char_index = value % base;

            result[i] = self.available_chars[char_index];
        }

        self.current += 1;

        Some(result)
    }
}

impl PatternsIterator {
    fn max_value(&self) -> usize {
        self.available_chars.len().pow(self.length as u32)
    }
}
