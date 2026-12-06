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

    return graph;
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

fn parse_line(line: &str) -> (u32, Vec<u32>) {
    let parts: Vec<&str> = line.split('-').collect();

    assert_eq!(parts.len(), 2);

    let number: u32 = parts[0].parse().unwrap();

    let conected: Vec<u32> = parts[1].split(',').map(|c| c.parse().unwrap()).collect();

    (number, conected)
}
