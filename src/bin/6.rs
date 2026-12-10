use std::{collections::{HashMap, HashSet}, println};

fn buf_to_map_set_i32(buf: &str) -> HashMap<i32, HashSet<i32>> {
    let mut res: HashMap<i32, HashSet<i32>> = HashMap::new();
    for edges in buf.split('\n') {
        if edges.is_empty() {
            break;
        }

        let parts: Vec<&str> = edges.split('-').collect();

        let cur_node: i32 = parts[0].parse().unwrap();
        for next_node in parts[1].split(',') {
            let n_node: i32 = next_node.parse().unwrap();
            res.entry(cur_node).or_default().insert(n_node);
            res.entry(n_node).or_default().insert(cur_node);
        }
    }

    res
}

fn visit(n: i32, cur_dist: i32, dist: &mut HashMap<i32, i32>, graph: &HashMap<i32, HashSet<i32>> ) {    
    if dist.get(&n).unwrap_or(&i32::MAX) <= &cur_dist {
        return;
    }
    dist.insert(n, cur_dist);
    
    for next_node in &graph[&n] {
        visit(*next_node, cur_dist + 1, dist, graph);
    }
}

fn center_node(buf: &str) -> i32 {
    let graph = buf_to_map_set_i32(buf);
    // println!("map = {:?}", m);
    let mut dist_from_edge = HashMap::new();
    let mut to_visit = Vec::new();
    for (from_n, to_ns) in &graph {
        if to_ns.len() < 4 {
            dist_from_edge.insert(*from_n, 0);
            if to_ns.len() == 3 {
                to_visit.push(*from_n);
            }
        }
    }
    // println!("To vist: {:?}", to_visit);

    while let Some(next_node) = to_visit.pop() {
        for next_node in &graph[&next_node] {
            visit(*next_node, 1, &mut dist_from_edge, &graph);
        } 
    }

    // println!("Distances={:?}", dist_from_edge);

    let mut cur_dis = i32::MIN;
    let mut cur_node = i32::MIN;
    for (node, dist) in dist_from_edge {
        if dist > cur_dis {
            cur_dis = dist;
            cur_node = node;
        }
    }

    cur_node
}

fn main() {
    let buf = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
    println!("Result = {}", center_node(buf));

    let buf = include_str!("input6.txt");
    println!("Answer for part 1 = {}", center_node(buf));
}