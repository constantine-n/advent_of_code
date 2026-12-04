type Instrictions = Vec<char>;

fn main() {
    let result = apply_instructions("wara".chars().collect(), 50);
    println!("{}", result);
}

// edge cases:
// only one color - just this color
// no ? - just repeat what we have
// only ? - any color

fn apply_instructions(instrictions: Instrictions, length: usize) -> String {
    let mut result = String::new();

    for i in 0..length {
        let instruction_index = i % instrictions.len();

        result.push(instrictions[instruction_index]);
    }

    result
}
