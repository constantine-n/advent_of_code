use core::num;
use std::collections::{HashMap, HashSet};

pub fn parse(str: &str) -> HashMap<u8, HashSet<u8>> {
    let mut graph: HashMap<u8, HashSet<u8>> = HashMap::new();

    let lines = str.split_whitespace().map(parse_line);

    for (current, connections) in lines {
        for connection in connections {
            append_graph(&mut graph, current, connection);
            append_graph(&mut graph, connection, current);
        }
    }

    graph
}

fn append_graph(graph: &mut HashMap<u8, HashSet<u8>>, from: u8, to: u8) {
    let mut set: HashSet<u8>;
    if let Some(old_set) = graph.get(&from) {
        set = old_set.clone();
    } else {
        set = HashSet::new();
    }
    set.insert(to);
    graph.insert(from, set);
}

fn parse_line(line: &str) -> (u8, Vec<u8>) {
    let parts: Vec<&str> = line.split('-').collect();

    assert_eq!(parts.len(), 2);

    let number: u8 = parts[0].parse().unwrap();

    let conected: Vec<u8> = parts[1].split(',').map(|c| c.parse().unwrap()).collect();

    (number, conected)
}
