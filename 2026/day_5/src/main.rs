use std::io::{self, Read};
mod combinations_generator;
mod operation;
mod parser;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    println!("Length: {}", input);

    let operations = parser::parse(&input);

    println!("{}", operations.len());

    let generator = combinations_generator::CombinationsGenerator::new(3, operations);

    for operations in generator {
        let string = operations
            .iter()
            .fold(String::new(), |acc, x| acc + &x.to_string());

        println!("{}", string);
    }
}
