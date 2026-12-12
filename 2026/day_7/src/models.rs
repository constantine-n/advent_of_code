use core::fmt;
use std::collections::HashSet;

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
    Opposite { opposite: Element, center: Element },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Eq, Hash, PartialEq, Debug)]
pub struct Cross {
    pub base_1: CrossNode,
    pub base_2: CrossNode,

    pub base_1_top_extension: Vec<Element>,
    pub base_2_top_extension: Vec<Element>,
    pub base_1_bot_extension: Vec<Element>,
    pub base_2_bot_extension: Vec<Element>,
}

#[derive(Clone, Hash, Eq, PartialEq, Debug)]
pub struct CrossNode {
    pub center: Element,
    pub first: Element,
    pub second: Element,
}

impl Cross {
    fn center(&self) -> Element {
        self.base_1.center.clone()
    }
}

impl CrossNode {
    pub fn all(&self) -> HashSet<Element> {
        HashSet::from([
            self.center.to_string(),
            self.first.to_string(),
            self.second.to_string(),
        ])
    }
}

impl Condition {
    pub fn depends_on(&self) -> Vec<Element> {
        match &self {
            Condition::At { x, y } => vec![],
            Condition::From { element, dx, dy } => vec![element.clone()],
            Condition::Between { first, second } => vec![first.clone(), second.clone()],
            Condition::From { element, dx, dy } => vec![element.clone()],
            Condition::Opposite { opposite, center } => vec![opposite.clone(), center.clone()],
        }
    }
}

impl Coord {
    pub fn middle_with_another(&self, another: &Self) -> Self {
        Self {
            x: Self::middle(self.x, another.x),
            y: Self::middle(self.y, another.y),
        }
    }

    pub fn opposite_through_center(&self, center: &Self) -> Self {
        let dx = center.x - self.x;
        let dy = center.y - self.y;
        Coord {
            x: center.x + dx,
            y: center.y + dy,
        }
    }

    fn middle(a: i32, b: i32) -> i32 {
        if a == b {
            return a;
        }

        let all = vec![a, b];
        let max = all.iter().max().unwrap();
        let min = all.iter().min().unwrap();

        let diff = max - min;

        min + diff / 2
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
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
            Condition::Opposite { opposite, center } => {
                write!(f, "is opposite to {opposite} through {center}")
            }
        }
    }
}
