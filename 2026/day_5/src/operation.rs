use std::fmt::{self, format, write};

use crate::operation::Operation::*;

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
            Add(val) => format!("add {val}"),
            Mul(val) => format!("mul {val}"),
            Div(val) => format!("div {val}"),
            Rep(from, to) => format!("rep from {from} to {to}"),
            Oct => String::from("oct"),
            Bksp => String::from("bksp"),
        };

        write!(f, "{}", string)
    }
}
