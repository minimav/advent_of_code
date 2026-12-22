use std::time::Instant;
use std::collections::{HashSet, HashMap};
use std::cmp::{min, max};

fn parse_line(line: &str) -> Vec<u64> {
    let mut numbers = Vec::new();
    for part in line.split('-') {
        if part.contains(',') {
            part.split(',').for_each(|s| numbers.push(s.parse().unwrap()));
        } else {
            numbers.push(part.parse().unwrap());
        }
    }
    return numbers;
}

fn parse_connections(contents: &str) -> HashSet<(u64, u64)> {
    let mut connections = HashSet::new();
    for line in contents.split("\n") {
        let nodes = parse_line(line);
        for node in nodes.iter().skip(1) {
            connections.insert((min(nodes[0], *node), max(nodes[0], *node)));
        }
    }
    return connections;
}

fn parse_connections_by_node(contents: &str) -> HashMap<u64, HashSet<u64>> {
    let mut connections = HashMap::<u64, HashSet<u64>>::new();
    for line in contents.split("\n") {
        let nodes = parse_line(line);
        for node in nodes.iter().skip(1) {
            connections.entry(nodes[0])
              .and_modify(|x| { x.insert(*node); })
              .or_insert(HashSet::from([*node]));
            connections.entry(*node)
              .and_modify(|x| { x.insert(nodes[0]); })
              .or_insert(HashSet::from([nodes[0]]));
        }
    }
    return connections;
}


fn part_1(contents: &str) -> u64 {
    let mut connections = parse_connections(contents);
    let mut iteration = 1;
    loop {
        let mut node_counts = HashMap::<u64, usize>::new();
        for (node_1, node_2) in connections.iter() {
            node_counts.entry(*node_1).and_modify(|x| *x += 1).or_insert(1);
            node_counts.entry(*node_2).and_modify(|x| *x += 1).or_insert(1);
        }
        
        let outer_layer: HashSet<&u64> = node_counts.iter().filter(|(_k, v)| v <= &&3usize).map(|(k, _v)| k).collect();
        let mut new_connections = HashSet::<(u64, u64)>::new();
        for (node_1, node_2) in connections.iter() {
            if outer_layer.contains(node_1) || outer_layer.contains(node_2) {
                continue
            }
            new_connections.insert((*node_1, *node_2));
        }
        if new_connections.len() == 0 {
            let remaining: Vec<&u64> = node_counts.iter().map(|(k, _v)| k).filter(|k| !outer_layer.contains(k)).collect();
            return *remaining[0];
        }
        connections = new_connections;
        iteration += 1;
    }
}

fn part_2(contents: &str, examples: Vec<(u64, (usize, usize))>, light: u64) -> &str {
    let connections = parse_connections_by_node(contents);
    let mut locations = HashMap::<u64, (usize, usize)>::new();
    examples.iter().for_each(|(k, (x, y))| { locations.insert(*k, (*x, *y)); });
   
    /*
    Approach:
    Assign lights to layers from part 1. Then from each candidate we can work
    out locations of adjoining lights based on their layers. Two cases to 
    consider (brackets for edge of grid cases):

    1. Corner of layer
            (L-1)
        (L-1) L L
              L
    2. Non-corner edge of layer - can tell 2 immediately in this case. With
       rotation covers top, bottom, left and right edges of the square cases.
           (L-1)
        (L)  L  L
            L+1
    */

    return "";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"), 6);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
vec![(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
7
), "12,22");
    }

}

fn main() {
    let start = Instant::now();
    let contents = include_str!("./input.txt");
    let part_1_answer = part_1(contents);
    println!("Answer for part 1 is: {}", part_1_answer);
    let part_2_answer = part_2(
        contents,
        vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    );
    println!("Answer for part 2 is: {}", part_2_answer);
    let duration = start.elapsed();
    println!("Took {:?} to solve this puzzle", duration);
}
