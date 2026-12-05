use core::num;
use std::fmt::{self, format, write};

use crate::operation::Operation::*;

static TEN: i32 = 10;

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
            Div(val) => format!("[\\{val}]"),
            Rep(from, to) => format!("[{from}->{to}]"),
            Oct => String::from("[oct]"),
            Bksp => String::from("[bksp]"),
        };

        write!(f, "{}", string)
    }
}

impl Operation {
    fn apply(&self, base: i32) -> i32 {
        match self {
            Add(v) => base + v,
            Mul(v) => base * v,
            Div(v) => base / v,
            Rep(from, to) => self.rep(base, *from, *to),
            _ => 0,
        }
    }

    fn rep(&self, base: i32, from: i32, to: i32) -> i32 {
        self.get_numbers(base)
            .iter()
            .map(|n| if *n == from { to } else { *n })
            .enumerate()
            .fold(0, |acc, (i, n)| acc + n * ten.pow(i as u32))
    }

    fn oct(&self, base: i32) {}

    fn get_numbers(&self, base: i32) -> Vec<i32> {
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
