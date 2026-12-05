use std::io::{self, Read};
mod operation;
mod parser;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    println!("Length: {}", input);

    let operations = parser::parse(&input);

    println!("{}", operations.len());

    for operation in operations {
        println!("{}", operation);
    }
}
