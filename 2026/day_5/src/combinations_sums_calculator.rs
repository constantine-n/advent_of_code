use core::num;
use std::{collections::HashSet, fmt::write};

use crate::Operation;

pub fn calculate(available_ops: Vec<Operation>) -> i32 {
    /// Numbers for which we calculated all possible operations
    let mut calculated_numbers: HashSet<i32> = HashSet::new();
    /// Numbers to check
    let mut available_numbers: HashSet<i32> = HashSet::from([0]);

    loop {
        let avail = available_numbers.clone();

        let next = avail.iter().next();

        match next {
            Some(next) => {
                let current = calculate_number(*next, &available_ops);

                let new_available = calculated_numbers.difference(&current);

                available_numbers.extend(new_available);
                available_numbers.remove(next);
                calculated_numbers.insert(*next);
            }
            None => break,
        }
    }

    println!("calculated_numbers {}", calculated_numbers.len());
    calculated_numbers.iter().sum()
}

fn calculate_number(number: i32, available_ops: &Vec<Operation>) -> HashSet<i32> {
    let mut result = HashSet::new();

    for op in available_ops {
        let res = op.apply(number);
        if is_legit(res) {
            result.insert(res);
        }
    }

    result
}

fn is_legit(number: i32) -> bool {
    number < 10_000 && number > 0
}

mod calculator_tests {
    use super::*;
    use Operation::*;

    #[test]
    fn test_calculate_number() {
        let ops: Vec<Operation> = vec![Add(6)];
        let res = calculate_number(0, &ops);

        assert_eq!(res, HashSet::from([6]))
    }
}
