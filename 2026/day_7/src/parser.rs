use crate::models::{self, *};

pub fn parse(str: &str) {
    let instructions: Vec<Instruction> = str.split('\n').map(parse_line).collect();
}

fn parse_line(line: &str) -> Instruction {
    Instruction {
        element: String::from("lol"),
        condition: Condition::At { x: 3, y: 2 },
    }
}
