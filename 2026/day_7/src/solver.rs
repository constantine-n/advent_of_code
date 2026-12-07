use crate::models::*;
use std::collections::HashMap;

pub struct Solver {
    instructions: HashMap<Element, Instruction>,
}

impl Solver {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        let instructions: HashMap<Element, Instruction> =
            instructions.iter().fold(HashMap::new(), |mut acc, e| {
                acc.insert(e.element.clone(), e.clone());
                acc
            });

        Solver { instructions }
    }

    pub fn solve(&self) {
        let shovel_instruction = self.find_instruction_of_element("SHOVEL");

        let solved = self.solve_instruction(&shovel_instruction);
        println!("{shovel_instruction}");
        println!("solved {} {}", solved.x, solved.y);
    }

    fn solve_instruction(&self, instruction: &Instruction) -> Coord {
        match instruction.condition.clone() {
            Condition::At { x, y } => Coord { x, y },
            Condition::From { element, dx, dy } => {
                let target = self.solve_element(&element);

                Coord {
                    x: target.x + dx,
                    y: target.y + dy,
                }
            }
            Condition::Between { first, second } => {
                let first_target = self.solve_element(&first);
                let second_target = self.solve_element(&second);

                first_target.middle_with_another(second_target)
            }
        }
    }

    fn find_instruction_of_element(&self, element: &str) -> Instruction {
        if let instruction = self.instructions.get(element) {
            instruction.unwrap().clone()
        } else {
            panic!("No direct instruction for {element}");
        }
    }

    fn solve_element(&self, element: &Element) -> Coord {
        let instruction = self.find_instruction_of_element(element);

        self.solve_instruction(&instruction)
    }
}
