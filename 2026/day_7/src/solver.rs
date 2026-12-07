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

        println!("{shovel_instruction}");
    }

    fn solve_instruction(&self, instruction: Instruction) -> (i32, i32) {
        (0, 0)
    }

    fn find_instruction_of_element(&self, element: &str) -> Instruction {
        if let instruction = self.instructions.get(element) {
            instruction.unwrap().clone()
        } else {
            panic!("No direct instruction for {element}");
        }
    }
}
