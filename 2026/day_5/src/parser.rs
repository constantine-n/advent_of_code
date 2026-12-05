use crate::operation::{Operation, Operation::*};

pub fn parse(input: &String) -> Vec<Operation> {
    input
        .split_whitespace()
        .map(|s| &s[1..s.len() - 1])
        .map(parse_operaion)
        .collect()
}

fn parse_operaion(string: &str) -> Operation {
    match string {
        "oct" => Oct,
        "bksp" => Bksp,
        add if add.len() == 1 => Add(add.parse().unwrap()),
        mul if mul.contains('*') => Mul(i32_from_char_at_index(string, 1)),
        div if div.contains('/') => Div(i32_from_char_at_index(string, 1)),
        rep if rep.contains("->") => Rep(
            i32_from_char_at_index(string, 0),
            i32_from_char_at_index(string, 3),
        ),

        _ => panic!("Unknown operation: {string}"),
    }
}

fn i32_from_char_at_index(string: &str, index: usize) -> i32 {
    let char = string.chars().nth(index);
    match char {
        Some(c) => String::from(c).parse().unwrap(),
        None => panic!("No number: {string}"),
    }
}
