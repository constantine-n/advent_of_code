use std::io::{self, Read};
type Field = Vec<Vec<bool>>;

struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    fn string(&self) -> String {
        format!("x: {}, y: {}", self.x, self.y)
    }
}

fn main() {
    let mut input = String::new();

    _ = io::stdin().read_to_string(&mut input);

    let field = read_field(input);
    print_field(&field);
    let count = count_squares(field, true);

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

fn count_squares(field: Field, include_rotated: bool) -> i32 {
    let mut counter = 0;

    for (y, row) in field.iter().enumerate() {
        for (x, element) in row.iter().enumerate() {
            if !element {
                continue;
            }

            for next_x in (x + 1)..field.len() {
                if field[y][next_x] {
                    let has_square = identify_square(x, y, next_x, &field);
                    if has_square {
                        counter += 1;
                    }
                }

                if !include_rotated {
                    continue;
                }

                for next_y in (y + 1)..field.len() {
                    if !field[next_y][next_x] {
                        continue;
                    }
                    let has_square = identify_rotated_square(x, y, next_x, next_y, &field);
                    if has_square {
                        counter += 1;
                    }
                }
            }
        }
    }

    counter
}

fn identify_square(x: usize, y: usize, next_x: usize, field: &Field) -> bool {
    println!("x {}, y {}, next_x {}", x, y, next_x);
    let distance = next_x - x;

    println!("field.len() {} y {} distance {}", field.len(), y, distance);
    if field.len() <= y + distance {
        println!("continue");
        return false;
    }

    let bl = field[y + distance][x];
    let br = field[y + distance][x + distance];
    let tr = field[y][x + distance];

    println!("{} {} {}", bl, br, tr);

    bl & br & tr
}

fn identify_rotated_square(
    x: usize,
    y: usize,
    next_x: usize,
    next_y: usize,
    field: &Field,
) -> bool {
    let dx = next_x - x;
    let dy = next_y - y;

    if next_x < dy || x < dy {
        println!("out of the bounds x {} y {} dx {} dy {}", x, y, dx, dy);
        return false;
    }

    println!("x {}, y {}, next_x {} next_y {}", x, y, next_x, next_y);
    let br_c = Coordinate {
        x: next_x - dy, // fixed
        y: y + dy + dx, // fixed
    };

    let bl_c = Coordinate {
        x: x - dy,
        y: y + dx,
    };

    let bl = field_value_at_coordinate(field, &bl_c);
    let br = field_value_at_coordinate(field, &br_c);

    println!("bl {} br {}", bl_c.string(), br_c.string());
    println!("comparison {} {}", bl, br);

    bl & br
}

fn field_contains_coordinate(field: &Field, coordinate: &Coordinate) -> bool {
    let contains = coordinate.x >= 0
        && coordinate.y >= 0
        && field.len() > coordinate.y
        && field[0].len() > coordinate.x;

    if !contains {
        println!("OUT OF coordinate {}", coordinate.string());
    }

    return contains;
}

fn field_value_at_coordinate(field: &Field, coordinate: &Coordinate) -> bool {
    field_contains_coordinate(field, coordinate) && field[coordinate.y][coordinate.x]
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
