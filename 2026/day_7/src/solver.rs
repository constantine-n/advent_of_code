use crate::models::*;
use std::collections::HashMap;

pub struct Solver {
    instructions: Vec<Instruction>,
    solved: HashMap<Element, Coord>,
}

impl Solver {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Solver {
            instructions,
            solved: HashMap::new(),
        }
    }

    pub fn solve(&mut self) {
        let mut counter = 0;
        let mut solved_before = 0;
        loop {
            counter += 1;
            println!("Iteration {counter}");
            for ins in &self.instructions {
                if let Some(res) = self.solve_instruction(ins) {
                    self.solved.insert(ins.element.clone(), res);
                }
            }
            let solved = self.solved.len();
            println!("Solved {solved}");

            if solved == solved_before {
                break;
            }
            solved_before = solved;
        }

        let x_solution = self.solved.get("X");
        println!("Is solved {}", !x_solution.is_none());

        self.find_missing("X".to_string());

        println!("SOLVED");

        for (sol, _) in &self.solved {
            println!("{sol}");
        }
    }

    fn solve_instruction(&self, instruction: &Instruction) -> Option<Coord> {
        if let Some(solution) = self.solved.get(&instruction.element) {
            return Some(*solution);
        }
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
                    Some(first_target.middle_with_another(second_target))
                } else {
                    None
                }
            }
            Condition::Opposite { opposite, center } => {
                if let Some(opposite_coord) = self.solved.get(&opposite)
                    && let Some(center_coord) = self.solved.get(&center)
                {
                    Some(opposite_coord.opposite_through_center(center_coord))
                } else {
                    None
                }
            }
        }
    }

    fn solve_element(&self, element: &Element) -> Option<&Coord> {
        self.solved.get(element)
    }

    fn find_missing(&self, element: Element) {
        let instruction = self.instructions.iter().find(|e| e.element == element);

        if let Some(ins) = instruction {
            let depends_on = ins.condition.depends_on();
            for dep in depends_on {
                println!("{dep} {}", self.solved.get(&dep).is_none());
            }
        } else {
            panic!("WTF");
        }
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
