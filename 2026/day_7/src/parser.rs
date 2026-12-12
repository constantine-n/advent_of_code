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

    parse_crosses(&instructions);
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

fn parse_crosses(instructions: &Vec<Instruction>) -> HashSet<Cross> {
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

    let crosses: HashSet<Cross> = nodes
        .iter()
        .filter_map(|node| {
            let candidate = nodes.iter().find(|candidate| {
                node.center == candidate.center
                    && candidate.all().intersection(&node.all()).count() == 1
            });
            if let Some(candidate) = candidate {
                let base_1 = node;
                let base_2 = candidate;
                let base_1_bot_extension = extend_line(
                    &Vec::from([base_1.center.clone(), base_1.second.clone()]),
                    &nodes,
                    base_1.first.clone(),
                );

                let base_1_top_extension = extend_line(
                    &Vec::from([base_1.first.clone(), base_1.center.clone()]),
                    &nodes,
                    base_1.second.clone(),
                );

                let base_2_bot_extension = extend_line(
                    &Vec::from([base_2.center.clone(), base_2.second.clone()]),
                    &nodes,
                    base_2.first.clone(),
                );

                let base_2_top_extension = extend_line(
                    &Vec::from([base_2.first.clone(), base_2.center.clone()]),
                    &nodes,
                    base_2.second.clone(),
                );

                Some(Cross {
                    base_1: base_1.clone(),
                    base_2: base_2.clone(),
                    base_1_bot_extension,
                    base_1_top_extension,
                    base_2_bot_extension,
                    base_2_top_extension,
                })
            } else {
                None
            }
        })
        .map(|cross| extend_cross(cross, &nodes))
        .collect();

    println!("==============");
    println!("crosses {}", crosses.len());
    for cross in &crosses {
        println!(
            "{} {} {} {} {}",
            cross.base_1.center,
            cross.base_1_bot_extension.len(),
            cross.base_1_top_extension.len(),
            cross.base_2_bot_extension.len(),
            cross.base_2_top_extension.len()
        )
    }
    println!("==============");

    crosses
}

fn extend_cross(cross: Cross, nodes: &Vec<CrossNode>) -> Cross {
    cross
}

fn extend_line(line: &Vec<Element>, nodes: &Vec<CrossNode>, exclude: Element) -> Vec<Element> {
    let mut extended = line.clone();
    if line.len() < 2 {
        return extended;
    }

    let mut current_i = 1;
    loop {
        let mut previous: Element = line[current_i - 1].clone();
        let mut current: Element = line[current_i].clone();

        let next = nodes.iter().find_map(|node| {
            let all = node.all();
            let cur = HashSet::from([previous.clone(), current.clone()]);
            let mut diff = all.difference(&cur);

            if all.contains(&exclude) || diff.clone().count() != 1 {
                return None;
            }

            if let Some(next) = diff.next() {
                return Some(next.clone());
            }

            None
        });

        if let Some(next) = next {
            extended.push(next.clone());
        } else {
            break;
        }
    }

    extended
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
