use std::io::{self, Read};

mod models;
mod parser;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    parser::parse(&input);
    println!("Hello, world!");
}
