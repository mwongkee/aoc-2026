use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, UnGraph}};
use std::collections::HashMap;
use petgraph::algo::dijkstra;

fn main() {

    let mut g2 = UnGraph::<(), ()>::default();
    let mut edges: Vec<(u32, u32)> = Vec::new();

    // let mut d: HashMap<i32, i32> = HashMap::new();
    // let mut coords: HashMap<i32, (i32, i32)> = HashMap::new();

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/6a.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();
    let mut max_nodes = 0;
    for line in lines {
        let a: Vec<&str> = line.split('-').collect();
        let n1 = a.get(0).unwrap();

        let n2s: Vec<&str> = a.get(1).unwrap().split(',').collect(); 
        println!("n2s {:?}", n2s);
        
        let n1i = n1.parse::<i32>().unwrap(); 
        if n1i > max_nodes {
            max_nodes = n1i;
        }
        for n2 in n2s {
            println!("{n1}->{n2}");
            let n2i = n2.to_string().parse::<i32>().unwrap();
            if n2i > max_nodes {
                max_nodes = n2i;
            }
            edges.push((n1.parse::<u32>().unwrap(), n2i as u32));
        }
    }
    println!("max:{max_nodes}");

    for i in 0..=max_nodes {
        g2.add_node(());
    }
    println!("{:?}", g2);

    for edge in edges {
        // println!("{:?}, {:?}", edge.0, edge.1);
        g2.add_edge(NodeIndex::new(edge.0 as usize), NodeIndex::new(edge.1 as usize), ());
        if edge.0 == 1 {
            println!("edge1: {:?}", edge.1);
        }
    }

    println!("g2 {:?}", g2);
    let mut max_dist = 9999999;


    for n1 in g2.node_indices() {
        let res = dijkstra(&g2, n1, None, |_| 1);
        // println!("{:?} {:?}", n1, res);

        let max_dist_i = res.values().reduce(|a, b| if a > b { a } else { b }).unwrap();
        // println!("max_dist_i {:?} {max_dist_i}", n1);
        if max_dist_i < &max_dist && *max_dist_i > 0 {
            max_dist = *max_dist_i;
            println!("nnnnn {:?} {max_dist}", n1);
        }

    }

    // coords.insert(1, (47, 30));
    // coords.insert(2, (29, 59));
    // coords.insert(3, (56, 35));


    let res = dijkstra(&g2, NodeIndex::from(2026), None, |_| 1);

    println!("{:?}", res.get(&NodeIndex::from(1)));
    println!("{:?}", res.get(&NodeIndex::from(2)));
    println!("{:?}", res.get(&NodeIndex::from(3)));
    // println!("{:?}", res);

    let cand1 = get_candidates((47, 30), 39);
    let cand2 = get_candidates((29, 59), 8);
    let cand3 = get_candidates((56, 35), 43);

    println!("cand1: {:?}", cand1);
    println!("cand2: {:?}", cand2);
    println!("cand3: {:?}", cand3);

    let mut intersection_set = HashSet::new();
    for element in cand1 {
        if cand2.contains(&element) && cand3.contains(&element) {
            intersection_set.insert(element);
        }
        if element.0 >= 21 && element.0 <= 37 && element.1 >= 51 && element.1 <= 67 {
            println!("potential {:?}", element);
        }
    }
    // for element in cand3 {
    //     if cand2.contains(&element) && cand3.contains(&element) {
    //         intersection_set.insert(element);
    //     }
    //     // if element.0 >= 21 && element.0 <= 37 && element.1 >= 51 && element.1 <= 67 {
    //     //     println!("potential3 {:?}", element);
    //     // }
    // }

    for e in intersection_set {
        println!("{:?}", e);
    }

}

//1236

fn get_candidates(center: (i32, i32), distance: i32) -> HashSet<(i32, i32)> {
    let mut res: HashSet<(i32, i32)> = HashSet::new();

    for dx in -distance ..= distance {
        let dy = distance - dx.abs();
        res.insert((center.0 + dx, center.1 + dy));
        res.insert((center.0 + dx, center.1 - dy));
    }
    return res
}

// 36,58
// 35,57
// 37,59
// 34,56

/* 
(29, 51)
(33, 55)
(31, 53)
(30, 52)
(32, 54)
*/