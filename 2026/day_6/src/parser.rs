use core::num;
use std::{
    arch::x86_64::CpuidResult,
    collections::{HashMap, HashSet},
    ffi::os_str::Display,
    fmt,
    mem::swap,
    panic,
};

use crate::parser::MatchResult::{HorizontalMismatch, VerticalMismatch};

pub type Graph = HashMap<u32, HashSet<u32>>;
type Field = Vec<Vec<u32>>;
type SidePath = Vec<u32>;

struct SortRes {
    corners: HashSet<u32>,
    sides: HashSet<u32>,
    in_field: HashSet<u32>,
}

#[derive(Copy, Clone)]
struct Coord {
    x: usize,
    y: usize,
}

enum MatchResult {
    Match,
    VerticalMismatch,
    HorizontalMismatch,
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

pub fn parse(str: &str) -> Graph {
    let graph = parse_graph(str);
    let sort_res = sort_graph(&graph);
    println!(
        "{} {} {}",
        sort_res.corners.len(),
        sort_res.sides.len(),
        sort_res.in_field.len()
    );

    let paths = build_side_paths(&sort_res, &graph);

    let mut field: Field = field_from_side_paths(&paths);
    fill_in_field(&mut field, &graph, &paths);

    let middle = find_middle_node(&field);

    println!("middle {middle}");

    loop {
        let res = match_coords(&field);

        match res {
            VerticalMismatch => {
                println!("VerticalMismatch");
                flip_field_vertically(&mut field);
            }
            HorizontalMismatch => {
                println!("HorizontalMismatch");
                flip_field_horizontally(&mut field);
            }
            MatchResult::Match => break,
        }
    }

    let coordinates = get_2026_coordinates(&field);

    println!("res {coordinates}");
    for coord in get_real_coords(&field) {
        println!("coord {coord}");
    }
    graph
}

fn parse_graph(str: &str) -> Graph {
    let mut graph = Graph::new();

    let lines = str.split_whitespace().map(parse_line);

    for (current, connections) in lines {
        for connection in connections {
            append_graph(&mut graph, current, connection);
            append_graph(&mut graph, connection, current);
        }
    }

    graph
}

fn target_coords() -> Vec<Coord> {
    Vec::from([
          Coord { x: 47, y: 30 },
          Coord { x: 29, y: 59 },
          Coord { x: 56, y: 35 },
      ])

}

fn match_coords(field: &Field) -> MatchResult {
    let target_coords = target_coords();
    let real_coords = get_real_coords(field);

    for i in 0..target_coords.len() {
        for j in i + 1..target_coords.len() {
            let target_a = target_coords[i];
            let real_a = real_coords[i];

            let target_b = target_coords[j];
            let real_b = real_coords[j];

            if (target_a.y > target_b.y) != (real_a.y > real_b.y) {
                return VerticalMismatch;
            }
            if (target_a.x > target_b.x) != (real_a.x > real_b.x) {
                return HorizontalMismatch;
            }
        }
    }

    MatchResult::Match
}

fn get_real_coords(field: &Field) -> Vec<Coord> {
    let mut to_find: HashSet<u32> = HashSet::from([1, 2, 3]);
    let mut result: Vec<Coord> = (0..3).map(|e| Coord { x: 0, y: 0 }).collect();

    let len = field.len();

    for x in 0..len {
        for y in 0..len {
            let current = field[y][x];
            if to_find.contains(&current) {
                to_find.remove(&current);
                result[current as usize - 1] = Coord { x, y };

                if to_find.is_empty() {
                    return result;
                }
            }
        }
    }

    panic!("no id");
}

fn get_2026_coordinates(field: &Field) -> Coord {
    for (x, col) in field.iter().enumerate() {
        for (y, el) in col.iter().enumerate() {
            if *el == 2026 {
                return Coord { x, y };
            }
        }
    }

    panic!("WTF");
}

fn find_middle_node(field: &Field) -> u32 {
    let middle = field[0].len() / 2;
    field[middle][middle]
}

fn fill_in_field(field: &mut Field, graph: &Graph, side_paths: &Vec<SidePath>) {
    let len = field[0].len();

    let mut placed_nodes: HashSet<u32> =
        side_paths
            .iter()
            .flat_map(|e| e)
            .fold(HashSet::new(), |mut acc, e| {
                _ = acc.insert(*e);
                acc
            });

    for x in 1..len - 1 {
        for y in 1..len - 1 {
            let node_top = field[y - 1][x];
            let node_left = field[y][x - 1];
            let top_connections = graph[&node_top].clone();
            let left_connections = graph[&node_left].clone();

            let inter: Vec<_> = top_connections
                .intersection(&left_connections)
                .filter(|e| !placed_nodes.contains(e))
                .collect();

            assert_eq!(inter.len(), 1);
            let value = inter[0];
            field[y][x] = *value;
            placed_nodes.insert(*value);
        }
    }
}

fn field_from_side_paths(side_paths: &Vec<SidePath>) -> Field {
    let len = side_paths[0].len();
    let max_y = len - 1;
    let max_x = max_y;

    let mut field: Field = (0..len).map(|_| (0..len).map(|_| 0).collect()).collect();

    for (y, node) in side_paths[0].iter().enumerate() {
        field[y][0] = *node;
    }

    for (x, node) in side_paths[1].iter().enumerate() {
        field[max_y][x] = *node;
    }

    for (y, node) in side_paths[2].iter().rev().enumerate() {
        field[y][max_x] = *node;
    }

    for (x, node) in side_paths[3].iter().rev().enumerate() {
        field[0][x] = *node;
    }

    field
}

fn print_field(field: &Field) {
    let mut max = *field.iter().flat_map(|e| e).max().unwrap();

    println!("max {max}");

    let mut width = 1;

    while max > 0 {
        max /= 10;
        if max > 0 {
            width += 1;
        }
    }

    for row in field {
        let mut acc = String::new();
        for e in row {
            acc += &format!("{:─^width$}, ", e, width = width);
        }
        println!("{acc}");
    }
}

fn sort_graph(graph: &Graph) -> SortRes {
    let mut corners = HashSet::new();
    let mut sides = HashSet::new();
    let mut in_field = HashSet::new();

    for (node_id, connections) in graph {
        _ = match connections.len() {
            2 => corners.insert(*node_id),
            3 => sides.insert(*node_id),
            4 => in_field.insert(*node_id),
            _ => panic!("Unexpected len {}", connections.len()),
        }
    }

    SortRes {
        corners,
        sides,
        in_field,
    }
}

fn build_side_paths(sort_res: &SortRes, graph: &Graph) -> Vec<SidePath> {
    let mut side_paths: Vec<SidePath> = Vec::new();

    let corner = sort_res.corners.iter().next();

    let mut remaining_corners = sort_res.corners.clone();

    if let Some(corner) = corner {
        let initial_corner = corner.clone();
        let mut current_node = corner;
        remaining_corners.remove(corner);

        let mut current_path = vec![*corner];
        while !remaining_corners.is_empty() || side_paths.len() < 4 {
            let connections = graph.get(current_node).unwrap();
            // Handle next corner
            let next_corner = connections
                .iter()
                .find(|e| graph.get(e).unwrap().len() == 2 && remaining_corners.contains(e));

            if let Some(next_corner) = next_corner {
                current_path.push(*next_corner);
                println!("push next_corner {next_corner}");
                remaining_corners.remove(next_corner);
                current_node = next_corner;
                side_paths.push(current_path);
                current_path = Vec::new();
                current_path.push(*next_corner);
                continue;
            }

            // Handle next side node

            let next_side = connections.iter().find(|n| {
                let is_side_node = graph.get(*n).unwrap().len() == 3;

                if !is_side_node {
                    return false;
                }

                let was_before_in_paths = side_paths.iter().flat_map(|e| e).any(|e| &e == n);
                let was_before_in_current_path = current_path.iter().any(|e| &e == n);

                !was_before_in_paths && !was_before_in_current_path
            });

            if let Some(next_side) = next_side {
                current_node = next_side;
                current_path.push(*next_side);
            } else {
                let is_last_path = side_paths.len() == 3;
                if is_last_path {
                    let mut path = current_path.clone();
                    path.push(initial_corner);
                    side_paths.push(path);
                } else {
                    panic!("no where to go");
                }
            }
        }
    } else {
        panic!("No corners");
    }

    for path in &side_paths {
        println!("{}", path.len());
    }

    side_paths
}

fn append_graph(graph: &mut HashMap<u32, HashSet<u32>>, from: u32, to: u32) {
    let mut set: HashSet<u32>;
    if let Some(old_set) = graph.get(&from) {
        set = old_set.clone();
    } else {
        set = HashSet::new();
    }
    set.insert(to);
    graph.insert(from, set);
}

fn print_num_vec(title: &str, vec: &Vec<u32>) {
    let str = vec.iter().fold(String::new(), |acc, e| {
        if acc.is_empty() {
            format!("{e}")
        } else {
            format!("{acc}, {e}")
        }
    });
    println!("{title} {str}");
}

fn parse_line(line: &str) -> (u32, Vec<u32>) {
    let parts: Vec<&str> = line.split('-').collect();

    assert_eq!(parts.len(), 2);

    let number: u32 = parts[0].parse().unwrap();

    let conected: Vec<u32> = parts[1].split(',').map(|c| c.parse().unwrap()).collect();

    (number, conected)
}

fn flip_field_vertically(field: &mut Field) {
    let len = field.len();
    for x in 0..len {
        for y in 0..len / 2 {
            let rev_y = len - y - 1;
            let top_node = field[y][x];
            let bot_node = field[rev_y][x];

            field[y][x] = bot_node;
            field[rev_y][x] = top_node;
        }
    }
}

fn flip_field_horizontally(field: &mut Field) {
    let len = field.len();
    for x in 0..len / 2 {
        for y in 0..len {
            let rev_x = len - x - 1;
            let left_node = field[y][x];
            let right_node = field[y][rev_x];

            field[y][rev_x] = left_node;
            field[y][x] = right_node;
        }
    }
}
