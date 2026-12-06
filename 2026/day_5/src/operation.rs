use core::num;
use std::fmt::{self, format, write};

use crate::operation::Operation::*;

static TEN: i32 = 10;
static EIGHT: i32 = 8;

#[derive(Clone, Copy)]
pub enum Operation {
    Add(i32),
    Mul(i32),
    Div(i32),
    Rep(i32, i32),
    Oct,
    Bksp,
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let string = match self {
            Add(val) => format!("[{val}]"),
            Mul(val) => format!("[*{val}]"),
            Div(val) => format!("[/{val}]"),
            Rep(from, to) => format!("[{from}->{to}]"),
            Oct => String::from("[oct]"),
            Bksp => String::from("[bksp]"),
        };

        write!(f, "{}", string)
    }
}

impl Operation {
    pub fn calculate(operations: &Vec<Operation>) -> i32 {
        operations.iter().fold(0, |acc, op| op.apply(acc))
    }

    pub fn operations_to_string(operations: &Vec<Operation>) -> String {
        operations
            .iter()
            .fold(String::new(), |acc, op| acc + &op.to_string())
    }

    fn apply(&self, base: i32) -> i32 {
        match self {
            Add(v) => Self::add(base, v),
            Mul(v) => base * v,
            Div(v) => base / v,
            Rep(from, to) => Self::rep(base, *from, *to),
            Oct => Self::oct(base),
            Bksp => Self::bksp(base),
        }
    }

    fn add(base: i32, v: &i32) -> i32 {
        if base == 0 {
            return *v;
        }

        base * TEN + v
    }

    fn rep(base: i32, from: i32, to: i32) -> i32 {
        Self::get_numbers(base)
            .iter()
            .map(|n| if *n == from { to } else { *n })
            .enumerate()
            .fold(0, |acc, (i, n)| acc + n * TEN.pow(i as u32))
    }

    fn oct(base: i32) -> i32 {
        let string = format!("{base:o}");

        string.parse().unwrap()
    }

    fn bksp(base: i32) -> i32 {
        if base < TEN {
            return base;
        }

        Self::get_numbers(base)[1..]
            .iter()
            .enumerate()
            .fold(0, |acc, (i, e)| acc + TEN.pow(i as u32) * e)
    }

    fn get_numbers(base: i32) -> Vec<i32> {
        let mut counter = 0;
        let mut numbers: Vec<i32> = Vec::new();

        while TEN.pow(counter) < base {
            counter += 1;
            let new_number = base % TEN.pow(counter);

            numbers.push(new_number);
        }

        numbers
    }
}

#[cfg(test)]
mod operation_tests {
    use super::*;

    #[test]
    fn test_5() {
        let ops = [Operation::Add(9), Oct, Div(2)];
        let result = Operation::calculate(&Vec::from(ops));

        assert_eq!(result, 5);
    }

    #[test]
    fn test_8() {
        let ops = [Operation::Add(9), Mul(9), Oct, Bksp];
        let result = Operation::calculate(&Vec::from(ops));

        assert_eq!(result, 8);
    }

    #[test]
    fn test_oct() {
        let res = Operation::oct(123);

        assert_eq!(res, 173);
    }

    #[test]
    fn test_bksp() {
        let res = Operation::bksp(81);

        assert_eq!(res, 8);
    }

    #[test]
    fn test_get_numbers() {
        let res = Operation::get_numbers(123);

        let expected = Vec::from([3, 2, 1]);

        assert_eq!(res, expected);
    }
}
