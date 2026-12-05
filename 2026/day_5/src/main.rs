use std::io::{self, Read};

use crate::operation::Operation;
mod combinations_generator;
mod operation;
mod parser;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    println!("Length: {}", input);

    let operations = parser::parse(&input);

    println!("{}", operations.len());

    let generators: Vec<Vec<Operation>> = (1..=3)
        .map(|l| combinations_generator::CombinationsGenerator::new(l, &operations))
        .flat_map(|e| e)
        .collect();

    for operations in generators {
        let string = operations
            .iter()
            .fold(String::new(), |acc, x| acc + " " + &x.to_string());

        println!("{}", string);
    }
}
