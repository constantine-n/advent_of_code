use crate::operation::Operation;

pub fn parse(input: &String) -> Vec<Operation> {
    let mut tmp = input.split_whitespace().map(|s| &s[1..s.len() - 1]);
    println!("{}", tmp.next().unwrap_or("lol"));

    Vec::new()
}
