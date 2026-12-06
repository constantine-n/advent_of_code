use core::num;
use std::collections::{HashMap, HashSet};

pub fn parse(str: &str) -> HashMap<u32, HashSet<u32>> {
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    let lines = str.split_whitespace().map(parse_line);

    for (current, connections) in lines {
        for connection in connections {
            append_graph(&mut graph, current, connection);
            append_graph(&mut graph, connection, current);
        }
    }

    graph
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
