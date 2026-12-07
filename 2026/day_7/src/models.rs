use core::fmt;

pub type Element = String;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Instruction {
    pub element: Element,
    pub condition: Condition,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Condition {
    At { x: i32, y: i32 },
    From { element: Element, dx: i32, dy: i32 },
    Between { first: Element, second: Element },
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.element, self.condition)
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::At { x, y } => write!(f, "is at {x},{y}"),
            Condition::From { element, dx, dy } => write!(f, "is {dx},{dy} from {element}"),
            Condition::Between { first, second } => write!(f, "is between {first} and {second}"),
        }
    }
}
