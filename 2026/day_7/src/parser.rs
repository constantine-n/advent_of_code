use std::sync::LazyLock;

use crate::models::{self, *};
use regex::Regex;

static AT_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^([A-Z]+) is at ([-0-9]+),([-0-9]+)$").unwrap());
static FROM_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("^([A-Z]+) is ([\\+\\-0-9]+),([\\+\\-0-9]+) from ([A-Z])$").unwrap()
});
static BETWEEN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap());

pub fn parse(str: &str) {
    let instructions: Vec<Instruction> = str.split('\n').map(parse_line).collect();

    println!("scanned {}", instructions.len());
}

fn parse_line(line: &str) -> Instruction {
    match line {
        line if line.contains("at") => parse_at_instr(line),
        line if line.contains("from") => parse_from_instr(line),
        line if line.contains("between") => parse_between_instr(line),
        _ => panic!("Couldn't parse {line}"),
    }
}

fn parse_at_instr(line: &str) -> Instruction {
    let captures = AT_REGEX.captures(line);

    if let Some(captures) = captures
        && captures.len() == 3
    {
        let element: Element = String::from(&captures[0]);
        let x: i32 = captures[1].parse().unwrap();
        let y: i32 = captures[2].parse().unwrap();

        Instruction {
            element,
            condition: Condition::At { x, y },
        }
    } else {
        panic!("Couldn't capture 'at' from {line}");
    }
}

fn parse_from_instr(line: &str) -> Instruction {
    let captures = FROM_REGEX.captures(line);

    if let Some(captures) = captures
        && captures.len() == 4
    {
        let element: Element = String::from(&captures[0]);
        let dx: i32 = captures[1].parse().unwrap();
        let dy: i32 = captures[2].parse().unwrap();
        let target_element: Element = String::from(&captures[0]);

        Instruction {
            element,
            condition: Condition::From {
                element: target_element,
                dx,
                dy,
            },
        }
    } else {
        panic!("Couldn't capture 'at' from {line}");
    }
}

fn parse_between_instr(line: &str) -> Instruction {
    let captures = BETWEEN_REGEX.captures(line);

    if let Some(captures) = captures
        && captures.len() == 3
    {
        let element: Element = String::from(&captures[0]);
        let first: Element = String::from(&captures[1]);
        let second: Element = String::from(&captures[2]);

        Instruction {
            element,
            condition: Condition::Between { first, second },
        }
    } else {
        panic!("Couldn't capture 'at' from {line}");
    }
}
