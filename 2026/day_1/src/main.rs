use std::collections::HashMap;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();

    match io::stdin().read_to_string(&mut input) {
        Ok(_) => (),
        Err(error) => panic!("Error reading input {}", error),
    }

    let numbers: Vec<i32> = match input
        .split_whitespace()
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(numbers) => numbers,
        Err(err) => {
            eprintln!("Expected integers {err}");
            return;
        }
    };

    let counted_numbers = count(&numbers);

    let mut pairs: Vec<(&i32, &i32)> = counted_numbers.iter().collect();

    pairs.sort_by(|a, b| b.1.cmp(a.1));

    let winers: Vec<&i32> = pairs.iter().rev().take(3).map(|a| a.0).collect();

    let result: i32 = winers.iter().map(|&&n| n).product();
    dbg!(result);
}

fn count(numbers: &Vec<i32>) -> HashMap<i32, i32> {
    let mut counted_numbers: HashMap<i32, i32> = HashMap::new();

    for number in numbers {
        match counted_numbers.get(number) {
            Some(&count) => counted_numbers.insert(*number, count + 1),
            _ => counted_numbers.insert(*number, 1),
        };
    }

    return counted_numbers;
}
