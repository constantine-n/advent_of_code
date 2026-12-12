use std::{collections::HashSet, hash::Hash, sync::LazyLock};

use crate::models::{self, Condition::Between, *};
use regex::Regex;

static AT_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^([A-Z]+) is at ([-0-9]+),([-0-9]+)$").unwrap());
static FROM_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("^([A-Z]+) is ([\\+\\-0-9]+),([\\+\\-0-9]+) from ([A-Z]+)$").unwrap()
});
static BETWEEN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap());

pub fn parse(str: &str) -> Vec<Instruction> {
    let mut instructions: Vec<Instruction> = str
        .split('\n')
        .filter(|e| !e.is_empty())
        .map(parse_line)
        .into_iter()
        .flat_map(|ins| match &ins.condition {
            Condition::At { x, y } => vec![ins],
            Condition::From { element, dx, dy } => {
                vec![
                    ins.clone(),
                    Instruction {
                        element: element.clone(),
                        condition: Condition::From {
                            element: ins.element.clone(),
                            dx: -dx,
                            dy: -dy,
                        },
                    },
                ]
            }
            Condition::Between { first, second } => {
                build_between_instructions(ins.element, first.clone(), second.clone())
            }
            Condition::Opposite { opposite, center } => vec![ins],
        })
        .collect();

    println!("checking");
    instructions
}

fn parse_line(line: &str) -> Instruction {
    match line {
        line if line.contains("at") => parse_at_instr(line),
        line if line.contains("from") => parse_from_instr(line),
        line if line.contains("between") => parse_between_instr(line),
        _ => panic!("Couldn't parse {line}"),
    }
}

fn parse_crosses(instructions: &Vec<Instruction>) {
    let nodes: Vec<CrossNode> = instructions
        .iter()
        .filter_map(|ins| match &ins.condition {
            Condition::Between { first, second } => Some(CrossNode {
                center: ins.element.clone(),
                first: first.clone(),
                second: second.clone(),
            }),
            _ => None,
        })
        .collect();

    let _crosses: HashSet<Cross> = nodes.iter().filter_map(|node| {
        let candidate = nodes.iter().find(|candidate| {
            candidate.all().intersection(&node.all()).count() == 1
            && node.center != candidate.center
        });
        if let Some(candidate) = candidate {
            let base_1 = node;
            let base_2 = candidate;
            Some(Cross { base_1: base_1.clone(), base_2: base_2.clone() })
        } else {
            None
        }
    }).collect();

    for instruction in instructions {
        if let Condition::Between { first, second } = &instruction.condition {
            let all: HashSet<Element> = HashSet::from([
                instruction.element.to_string(),
                first.to_string(),
                second.to_string(),
            ]);

//             let found_it = instructions.iter().filter_map(|e| match &e.condition {
//                 Condition::Between { first, second } => {
//                     let all_internal: HashSet<Element> = HashSet::from([
//                         first.to_string(),
//                         second.to_string(),
//                         e.element.to_string(),
//                     ]);
//
//                     let count = all_internal.intersection(&all).count();
//
//                     if count == 2 && e.element != instruction.element {
//                         println!("HOBA {count} {} {}", e.element, instruction.element);
//                     }
//
//                     if count == 1 && e.element == instruction.element {
//                         println!("CENTER {}", e.element);
//                     }
//
//                     None
//                 }
//                 _ => None,
//             });

            /*
                        if !found_it.is_none() {
                            println!("YES!!!!!");
                        } else {
                            println!("no...");
                        }
            */
        }
    }
}

fn parse_at_instr(line: &str) -> Instruction {
    let captures = AT_REGEX.captures(line);

    if let Some(captures) = captures
        && captures.len() == 4
    {
        let element: Element = String::from(&captures[1]);
        let x: i32 = captures[2].parse().unwrap();
        let y: i32 = captures[3].parse().unwrap();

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
        && captures.len() == 5
    {
        let element: Element = String::from(&captures[1]);
        let dx: i32 = captures[2].parse().unwrap();
        let dy: i32 = captures[3].parse().unwrap();
        let target_element: Element = String::from(&captures[4]);

        Instruction {
            element,
            condition: Condition::From {
                element: target_element,
                dx,
                dy,
            },
        }
    } else {
        panic!("Couldn't capture 'from' from {line}");
    }
}

fn parse_between_instr(line: &str) -> Instruction {
    let captures = BETWEEN_REGEX.captures(line);

    if let Some(captures) = captures
        && captures.len() == 4
    {
        let element: Element = String::from(&captures[1]);
        let first: Element = String::from(&captures[2]);
        let second: Element = String::from(&captures[3]);

        Instruction {
            element,
            condition: Condition::Between { first, second },
        }
    } else {
        panic!("Couldn't capture 'between' from {line}");
    }
}

fn build_between_instructions(
    center: Element,
    first: Element,
    second: Element,
) -> Vec<Instruction> {
    vec![
        Instruction {
            element: center.clone(),
            condition: Condition::Between {
                first: first.clone(),
                second: second.clone(),
            },
        },
        Instruction {
            element: first.clone(),
            condition: Condition::Opposite {
                opposite: second.clone(),
                center: center.clone(),
            },
        },
        Instruction {
            element: second,
            condition: Condition::Opposite {
                opposite: first,
                center,
            },
        },
    ]
}

/*
    for instruction in &instructions {
        if let Condition::Between { first, second } = &instruction.condition {
            let all: HashSet<Element> = HashSet::from([
                instruction.element.to_string(),
                first.to_string(),
                second.to_string(),
            ]);

            let found_it = instructions.iter().find(|e| match &e.condition {
                Condition::From { element, dx, dy } => all.contains(&e.element),
                _ => false,
            });

            if !found_it.is_none() {
                println!("YES!!!!!");
            } else {
                println!("no...");
            }
        }
    }


*/
