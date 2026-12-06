use std::{
    collections::{HashMap, HashSet},
    io::{self, Read},
};

use crate::operation::Operation;
mod combinations_generator;
mod combinations_sums_calculator;
mod operation;
mod parser;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    println!("Length: {}", input);

    let operations = parser::parse(&input);

    println!("{}", operations.len());

    let result = combinations_sums_calculator::calculate(operations);

    print!("result {result}");
}

fn part_1(operations: &Vec<Operation>) {
    let combinations: Vec<Vec<Operation>> = (1..=3)
        .map(|l| combinations_generator::CombinationsGenerator::new(l, operations))
        .flat_map(|e| e)
        .collect();

    let combinatinos_number = combinations.iter().len();

    println!("combinations {combinatinos_number}");
    print_combinations(&combinations);

    let numbers_map: HashMap<i32, Vec<Operation>> =
        combinations
            .iter()
            .fold(HashMap::new(), |mut acc, operations| {
                let result = Operation::calculate(operations);

                if !acc.contains_key(&result) {
                    acc.insert(result, operations.clone());
                }

                acc
            });

    let mut numbers: Vec<(&i32, &Vec<Operation>)> =
        numbers_map.iter().fold(Vec::new(), |mut acc, pair| {
            acc.push(pair);

            acc
        });

    numbers.sort_by(|(value_a, _), (value_b, _)| value_a.cmp(value_b));

    for number in &numbers {
        println!("{} {}", number.0, Operation::operations_to_string(number.1));
    }

    let result = numbers.iter().fold(0, |acc, (val, op)| acc + **val);

    println!("Result {result}");
}

fn print_combinations(combinations: &Vec<Vec<Operation>>) {
    for operations in combinations {
        let string = operations
            .iter()
            .fold(String::new(), |acc, x| acc + " " + &x.to_string());

        println!("{}", string);
    }
}
