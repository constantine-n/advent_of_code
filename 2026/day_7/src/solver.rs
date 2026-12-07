use crate::models::*;

pub fn solve(instructions: &Vec<Instruction>) {
    let shovel_instruction = instructions
        .iter()
        .find(|ins| ins.element == "SHOVEL")
        .unwrap();

    println!("{shovel_instruction}");
}
