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
        _ => Add(2),
    }
}
