use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, UnGraph}};
use std::collections::HashMap;
use petgraph::algo::dijkstra;

fn main() {

    // let mut g: UnGraph<i32, i32, Undirected> = Graph::new();
    let mut e: HashMap<i32, NodeIndex> = HashMap::new();

    let mut edge_list: Vec<(u32, u32)> = Vec::new();

    let mut d: HashMap<i32, i32> = HashMap::new();
    let mut coords: HashMap<i32, (i32, i32)> = HashMap::new();

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/6a.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();
    for line in lines {
        let a: Vec<&str> = line.split('-').collect();
        let n1 = a.get(0).unwrap();

        let n2s: Vec<&str> = a.get(1).unwrap().split(',').collect(); 
        println!("{line}");
        
        let n1i = n1.parse::<i32>().unwrap(); 
        // {
        //     if !e.contains_key(&n1i) {
        //         e.insert(n1i, g.add_node(0));
        //     }

        // }
        for n2 in n2s {
            println!("{n1}->{n2}");
            let n2i = n2.parse::<i32>().unwrap();
            // if !e.contains_key(&n2i) {
            //     e.insert(n2i, g.add_node(0));
            // }
            // let node1 = e.get(&n1i).unwrap();
            // let node2 = e.get(&n2i).unwrap();
            // g.add_edge(*node1, *node2, 1);
            edge_list.push((n1.parse::<u32>().unwrap(), n2.parse::<u32>().unwrap()));
        }
    }

    let g = UnGraph::<i32, ()>::from_edges(&edge_list);
    println!("g {:?}", g);
    let mut max_dist = 9999999;


    for n1 in g.node_indices() {
        let res = dijkstra(&g, n1, None, |_| 1);
        // println!("{:?} {:?}", n1, res);

        let max_dist_i = res.values().reduce(|a, b| if a > b { a } else { b }).unwrap();
        // println!("max_dist_i {:?} {max_dist_i}", n1);
        if max_dist_i < &max_dist && *max_dist_i > 0 {
            max_dist = *max_dist_i;
            println!("nnnnn {:?} {max_dist}", n1);
        }

    }

    coords.insert(1, (47, 30));
    coords.insert(2, (29, 59));
    coords.insert(3, (56, 35));


    let res = dijkstra(&g, NodeIndex::from(2026), None, |_| 1);
    println!("{:?}", res.get(&NodeIndex::from(1)));
    println!("{:?}", res.get(&NodeIndex::from(2)));
    println!("{:?}", res.get(&NodeIndex::from(3)));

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

/* 
(36, 58)
(35, 57)
(29, 51)
(33, 55)
(34, 56)
(31, 53)
(30, 52)
(32, 54)
(37, 59)
*/