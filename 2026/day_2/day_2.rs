use std::collections::HashMap;
use std::io::{self, Read};

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)

fn main() {
    let mut input = String::new();

    io::stdin().read_to_string(&mut input);

    let mut previous: char = 'r';
    let mut total_distance: i32 = 0;

    for next in input.chars() {
        if next.is_whitespace() {
            continue;
        }
        total_distance += distance_from(&previous, &next);
        previous = next;
    }

    dbg!(total_distance);
}

fn distance_from(a: &char, b: &char) -> i32 {
    let pattern: HashMap<char, i32> =
        HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);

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
