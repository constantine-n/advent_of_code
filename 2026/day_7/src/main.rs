use std::io::{self, Read};

mod models;
mod parser;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    let instructions = parser::parse(&input);

    for instruction in instructions {
        println!("{instruction}");
    }
}
