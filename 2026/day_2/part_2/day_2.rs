use std::collections::BTreeMap;
use std::collections::HashMap;
use std::hash::Hash;
use std::io::{self, Read};

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)

fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input);

    let optimized_program = optimize_program(input);

    dbg!(&optimized_program);

    let total_distance = total_distance(optimized_program);

    dbg!(total_distance);
}

fn optimize_program(program: String) -> String {
    let mut result = String::new();
    let mut cursor: char = 'r';
    let mut buckets = make_buckets(program);

    while !buckets.is_empty() {
        let buckets_clone = buckets.clone();
        let max = buckets_clone
            .iter()
            .max_by_key(|(key, _)| distance_from(&cursor, key));

        match max {
            Some((key, value)) => {
                let suffix: String =
                    (0..*value).fold(String::new(), |acc, e| acc + &key.to_string());
                result += &suffix;
                buckets.remove(key);
            }
            None => panic!("No value!"),
        }
    }

    return result;
}

fn make_buckets(string: String) -> HashMap<char, i32> {
    let mut buckets: HashMap<char, i32> = HashMap::new();

    for next in string.chars() {
        if next.is_whitespace() {
            continue;
        }

        _ = match buckets.get(&next) {
            Some(count) => buckets.insert(next, count + 1),
            None => buckets.insert(next, 1),
        }
    }

    return buckets;
}

fn total_distance(program: String) -> i32 {
    let mut previous: char = 'r';
    let mut total_distance: i32 = 0;

    for next in program.chars() {
        if next.is_whitespace() {
            continue;
        }
        total_distance += distance_from(&previous, &next);
        previous = next;
    }

    return total_distance;
}

fn distance_from(a: &char, b: &char) -> i32 {
    let pattern = get_patern();
    let a_pos = pattern.get(a);
    let b_pos = pattern.get(b);

    return match (a_pos, b_pos) {
        (Some(a_pos), Some(b_pos)) => {
            let distance = distance_from_pos(a_pos, b_pos);

            println!(
                "From ({},{}) to ({},{}) is {}",
                a, a_pos, b, b_pos, distance
            );

            return distance;
        }
        _ => panic!("Some of chars are not defined (${}, ${})", a, b),
    };
}

// a - current
// b - next
// l - length (6)
//
// if b > a
// b - a
//
// if a > b
// l - a + b
//
// else (a == b)
// l

fn distance_from_pos(a_pos: &i32, b_pos: &i32) -> i32 {
    let length = 6;

    if a_pos == b_pos {
        return length;
    } else if b_pos > a_pos {
        return b_pos - a_pos;
    } else {
        return length - a_pos + b_pos;
    }
}

fn get_patern() -> HashMap<char, i32> {
    return HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
}
