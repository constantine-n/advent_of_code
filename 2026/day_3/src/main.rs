use std::io::{self, Read};
type Field = Vec<Vec<bool>>;

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    let field = read_field(input);
    print_field(&field);
    let count = count_squares(field);

    println!("result {}", count);
}

fn read_field(string: String) -> Field {
    let lines: Vec<_> = string
        .split_whitespace()
        .map(|row_line| {
            let row: Vec<bool> = row_line
                .chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => panic!("Unexpected char {}", c),
                })
                .collect();

            row
        })
        .collect();

    lines
}

fn count_squares(field: Field) -> i32 {
    let mut counter = 0;

    for (y, row) in field.iter().enumerate() {
        for (x, element) in row.iter().enumerate() {
            if !element {
                continue;
            }
            let adj = x + 1;
            let next_x = row[adj..].iter().position(|&x| x);

            match next_x {
                Some(next_x) => {
                    let next_x = next_x + adj;
                    println!("x {}, y {}, next_x {}", x, y, next_x);
                    let distance = next_x - x;

                    println!("field.len() {} y {} distance {}", field.len(), y, distance);
                    if field.len() <= y + distance {
                        println!("continue");
                        continue;
                    }

                    let bl = field[y + distance][x];
                    let br = field[y + distance][x + distance];
                    let tr = field[y][x + distance];

                    println!("{} {} {}", bl, br, tr);
                    if bl & br & tr {
                        counter += 1;
                    }
                }
                None => continue,
            }
        }
    }

    counter
}

fn print_field(field: &Field) {
    for (y, row) in field.iter().enumerate() {
        for (x, element) in row.iter().enumerate() {
            let printable = if *element { 'X' } else { '0' };
            print!("{}", printable);
        }
        println!("");
    }
}
