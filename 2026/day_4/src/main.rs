use std::{collections::HashSet, hash::Hash, iter};
static ILLEGIBLE_COLOR: char = '?';

fn main() {
    let expected: Vec<char> = "o??v???y".chars().collect();
    // let available = available_chars(&expected);
    let available: Vec<char> = "01".chars().collect();
    let iterator = PatternsIterator {
        current: 0,
        available_chars: available,
        length: 2,
    };

    println!("max_value {}", iterator.max_value());

    for e in iterator {
        println!("{}", chars_to_string(&e));
    }

    // let pattern: Vec<char> = "ovyvo".chars().collect();
    let pattern: Vec<char> = generate_pattern(&expected);
    let produced = apply_instructions(&pattern, expected.len());

    let is_valid = validate_instructions(&produced, &expected);

    println!(
        "expected {}, produced {}, is_valid {}",
        chars_to_string(&expected),
        chars_to_string(&produced),
        is_valid
    );
}

// edge cases:
// only one color - just this color
// no ? - just repeat what we have
// only ? - any color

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
    for pattern_length in 1..expected.len() {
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
    let mut curr: Vec<char> = (0..pattern_length).map(|_| expected[0]).collect();

    for i in 0..pattern_length {
        for j in i..pattern_length {
            let produced = apply_instructions(&curr, expected.len());
            if validate_instructions(&produced, expected) {
                return Some(curr);
            }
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
