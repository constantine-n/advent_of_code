use std::{
    collections::HashSet,
    io::{self, Read},
};

mod parser;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    let parsed = parser::parse(&input);
    /*
        let mut parsed_vec: Vec<(u32, HashSet<u32>)> =
            parsed.iter().map(|e| (*e.0, e.1.clone())).collect();

        parsed_vec.sort_by(|a, b| a.1.len().cmp(&b.1.len()));

        println!("{}", parsed.len());

        for elem in parsed_vec {
            println!("{} {}", elem.0, elem.1.len());
        }
    */
}
