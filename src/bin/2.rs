use std::{cmp::Reverse, collections::HashMap, println};

fn calc_dist(buf: &str) -> i32 {
    let waypoints = HashMap::from([
        ('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)
    ]);

    let mut cur = 'r';
    let mut cur_steps: i32;
    let mut res = 0;
    for c in buf.chars() {
        if !waypoints.contains_key(&c) {
            break;
        }
        cur_steps = waypoints[&c] - waypoints[&cur];
        if cur_steps <= 0 {
            cur_steps += 6;
        }
        res += cur_steps;
        cur = c;
    }

    res
}

fn rearranged_dist(buf: &str) -> i32{
    let waypoints = HashMap::from([
        ('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)
    ]);

    let mut num_insts: HashMap<char, i32> = HashMap::new();
    for c in buf.chars() {
        if !waypoints.contains_key(&c) {
            break;
        }
        if !num_insts.contains_key(&c) {
            num_insts.insert(c, 1);
        }
        else {
            *num_insts.get_mut(&c).unwrap() += 1;
        }
    }

    let mut waypoint_dists = HashMap::new();
    let mut cur_dist: i32;
    for cur_color in ['r', 'o', 'y', 'g', 'b', 'v'] {
        let mut dist_vec = Vec::with_capacity(6);
        for next_color in ['r', 'o', 'y', 'g', 'b', 'v'] {
            cur_dist = waypoints[&next_color] - waypoints[&cur_color];
            if cur_dist <= 0 {
                cur_dist += 6;
            }

            dist_vec.push((next_color, cur_dist));
        }
        dist_vec.sort_by_key(|(_, v)| Reverse(*v));
        waypoint_dists.insert(cur_color, dist_vec);
    }
    // println!("waypoint_dists = {waypoint_dists:?}");

    let mut res = 0;
    let mut cur_color = 'r';

    while num_insts.values().any(|v| *v > 0) {
        println!("num_insts = {num_insts:?}");
        for (next_color, dist) in &waypoint_dists[&cur_color] {
            let next_insts = *num_insts.get(next_color).unwrap_or(&0);
            if next_insts > 0 {
                res += *dist;
                res += 6 * (next_insts - 1);
                num_insts.insert(*next_color, 0);
                cur_color = *next_color;
                break;
            }
        }
    }

    res
}

fn main() {
    let buf = "obbvb";
    println!("Result for '{buf}': {}", calc_dist(buf));
    let buf = "roygbv";
    println!("Result for '{buf}': {}", calc_dist(buf));
    let buf = "vbgyor";
    println!("Result for '{buf}': {}", calc_dist(buf));
    let buf = "vvvvvv";
    println!("Result for '{buf}': {}", calc_dist(buf));

    let buf = include_str!("input2.txt");
    println!("Result for part 1: {}", calc_dist(buf));

    let buf = "rybryb";
    println!("Result for '{buf}': {}", rearranged_dist(buf));
    let buf = "vrvbvg";
    println!("Result for '{buf}': {}", rearranged_dist(buf));
    let buf = "groovyyoyo";
    println!("Result for '{buf}': {}", rearranged_dist(buf));
    let buf = "roygbvroygbvroygbv";
    println!("Result for '{buf}': {}", rearranged_dist(buf));

    let buf = include_str!("input2.txt");
    println!("Result for part 1: {}", rearranged_dist(buf));
}