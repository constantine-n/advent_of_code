use crate::models::*;
use std::collections::HashMap;

pub struct Solver {
    instructions: HashMap<Element, Instruction>,
    solved: HashMap<Element, Coord>,
}

impl Solver {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        let instructions: HashMap<Element, Instruction> =
            instructions.iter().fold(HashMap::new(), |mut acc, e| {
                acc.insert(e.element.clone(), e.clone());
                acc
            });

        Solver {
            instructions,
            solved: HashMap::new(),
        }
    }

    pub fn solve(&self) {
        let mut solved = 0;
        let mut unsolved = 0;

        for (el, ins) in &self.instructions {
            if self.solve_instruction(ins).is_none() {
                unsolved += 1;
            } else {
                solved += 1;
            }
        }

        println!("solved {solved} unsolved {unsolved}");
    }

    fn solve_instruction(&self, instruction: &Instruction) -> Option<Coord> {
        match instruction.condition.clone() {
            Condition::At { x, y } => Some(Coord { x, y }),
            Condition::From { element, dx, dy } => {
                self.solve_element(&element).map(|target| Coord {
                    x: target.x + dx,
                    y: target.y + dy,
                })
            }
            Condition::Between { first, second } => {
                if let Some(first_target) = self.solve_element(&first)
                    && let Some(second_target) = self.solve_element(&second)
                {
                    Some(first_target.middle_with_another(second_target.clone()))
                } else {
                    None
                }
            }
        }
    }

    fn find_instruction_of_element(&self, element: &str) -> Option<&Instruction> {
        self.instructions.get(element)
    }

    fn solve_element(&self, element: &Element) -> Option<&Coord> {
        self.solved.get(element)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        models::{Condition, Coord, Element, Instruction},
        solver::Solver,
    };

    #[test]
    fn test_between() {
        let solver = Solver::new(vec![
            make_ins_at_coord("F".to_string(), Coord { x: 9960, y: 13817 }),
            make_ins_at_coord("C".to_string(), Coord { x: 10410, y: 13777 }),
        ]);

        let ins = Instruction {
            element: "SHOVEL".to_string(),
            condition: Condition::Between {
                first: "F".to_string(),
                second: "C".to_string(),
            },
        };

        let res = solver.solve_instruction(&ins);

        assert!(!res.is_none());
        assert_eq!(res.unwrap(), Coord { x: 10185, y: 13797 });
    }

    fn make_ins_at_coord(element: Element, coord: Coord) -> Instruction {
        Instruction {
            element,
            condition: Condition::At {
                x: coord.x,
                y: coord.y,
            },
        }
    }
}
