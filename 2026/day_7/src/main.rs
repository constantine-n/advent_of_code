use std::io::{self, Read};

mod models;
mod parser;
mod solver;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    let instructions = parser::parse(&input);

    for instruction in &instructions {
        println!("{instruction}");
    }

    let solver = solver::Solver::new(instructions);

    solver.solve();
}
