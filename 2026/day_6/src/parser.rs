use core::num;
use std::collections::{HashMap, HashSet};

pub type Graph = HashMap<u32, HashSet<u32>>;

struct SortRes {
    corners: HashSet<u32>,
    sides: HashSet<u32>,
    in_field: HashSet<u32>,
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

    build_side_paths(&sort_res, &graph);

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

fn build_side_paths(sort_res: &SortRes, graph: &Graph) {
    let mut side_paths: Vec<Vec<u32>> = Vec::new();

    let corner = sort_res.corners.iter().next();

    let mut remaining_corners = sort_res.corners.clone();

    if let Some(corner) = corner {
        let mut current_node = corner;
        remaining_corners.remove(corner);

        let mut current_path = vec![*corner];
        print_num_vec("current_path", &current_path);
        while !remaining_corners.is_empty() {
            let connections = graph.get(current_node).unwrap();
            print_num_vec(
                "remaining_corners",
                &remaining_corners.iter().map(|e| *e).collect(),
            );
            // Handle next corner
            let next_corner = connections
                .iter()
                .find(|e| graph.get(e).unwrap().len() == 2 && remaining_corners.contains(e));

            if let Some(next_corner) = next_corner {
                current_path.push(*next_corner);
                println!("push next_corner {next_corner}");
                print_num_vec("push", &current_path);
                remaining_corners.remove(next_corner);
                print_num_vec(
                    "remaining_corners",
                    &remaining_corners.iter().map(|e| *e).collect(),
                );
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

                if was_before_in_current_path || was_before_in_paths {
                    println!("{n} was {was_before_in_current_path} {was_before_in_paths}");
                }
                !was_before_in_paths && !was_before_in_current_path
            });

            if let Some(next_side) = next_side {
                current_node = next_side;
                current_path.push(*next_side);
                println!("next_side {next_side}");
                print_num_vec("push", &current_path);
            } else {
                panic!("no where to go");
            }
        }
    } else {
        panic!("No corners");
    }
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
