use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, UnGraph}};
use std::collections::HashMap;
use regex::Regex;
use petgraph::algo::dijkstra;
use plotters::prelude::*; 

fn main() {

    let mut g = Graph::<(), ()>::default();
    let mut edges: Vec<(String, String)> = Vec::new();

    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let mut relatives: HashMap<String, (i32, i32, String)> = HashMap::new();
    let mut betweens: HashMap<String, (String, String)> = HashMap::new();
    let mut nodes: HashMap<String, NodeIndex> = HashMap::new();

    g.add_node(());
    g.add_edge(NodeIndex::from(0), NodeIndex::from(0),());

    let coords_re = Regex::new(r"([A-Z]*) is at (\d+),(\d+)").unwrap();
    let relatives_re = Regex::new(r"([A-Z]*) is ([-+]\d+),([-+]\d+) from ([A-Z]*)").unwrap();
    let betweens_re = Regex::new(r"([A-Z]*) is between ([A-Z]*) and ([A-Z]*)").unwrap();

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/7a.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();

    for line in lines {
        if let Some(crds) = coords_re.captures(&line) {
            println!("{:?} {:?}", line, crds);
            let f1 = crds.get(1).unwrap().as_str();
            let f2 = crds.get(2).unwrap().as_str().parse::<i32>().unwrap();
            let f3 = crds.get(3).unwrap().as_str().parse::<i32>().unwrap();
            coords.insert(String::from(f1), (f2, f3));
        }
        else if let Some(rels) = relatives_re.captures(&line) {
            println!("{:?} {:?}", line, rels);
            let f1 = rels.get(1).unwrap().as_str();
            let f2 = rels.get(2).unwrap().as_str().parse::<i32>().unwrap();
            let f3 = rels.get(3).unwrap().as_str().parse::<i32>().unwrap();
            let f4 = rels.get(4).unwrap().as_str();
            relatives.insert(String::from(f1), (f2, f3, String::from(f4)));
            edges.push((String::from(f1), String::from(f4)));
            add_node(&f1.to_string(), &mut nodes, &mut g);
            add_node(&f4.to_string(), &mut nodes, &mut g);
            add_edge(&f1.to_string(), &f4.to_string(), &nodes, &mut g);
        }
        else if let Some(btws) = betweens_re.captures(&line) {
            println!("{:?} {:?}", line, btws);
            let f1 = btws.get(1).unwrap().as_str();
            let f2 = btws.get(2).unwrap().as_str();
            let f3 = btws.get(3).unwrap().as_str();
            betweens.insert(String::from(f1), (String::from(f2), String::from(f3)));
            edges.push((String::from(f1), String::from(f2)));
            edges.push((String::from(f1), String::from(f3)));
            add_node(&f1.to_string(), &mut nodes, &mut g);
            add_node(&f2.to_string(), &mut nodes, &mut g);
            add_node(&f3.to_string(), &mut nodes, &mut g);
            add_edge(&f1.to_string(), &f2.to_string(), &nodes, &mut g);
            add_edge(&f1.to_string(), &f3.to_string(), &nodes, &mut g);
        } else {
            println!("Couldn't match");
        }
    }


    println!("coords");
    // for coord in coords {
    //     println!("{:?}", coord);
    // }

    // println!("rels");
    // for rel in relatives {
    //     println!("{:?}", rel);
    // }

    // println!("betweens");
    // for bet in betweens {
    //     println!("{:?}", bet);
    // }

    // println!("edges");
    // for edge in edges {
    //     println!("{:?}", edge);
    // }

    let res = dijkstra(&g, *nodes.get("SHOVEL").unwrap(), None, |_| 1);
    println!("dijkstra: {:?}", res);
    println!("{:?}", g);

    println!("{:?}", nodes);

    let mut sorted_dist: Vec<_> = res.iter().collect();
    sorted_dist.sort_by(|a, b| b.1.cmp(a.1));

    let reverse_node_lookup: HashMap<_, _> = nodes.iter().map(|a| (a.1, a.0)).collect();
    
    for (k, v) in sorted_dist {
        println!("{:?} {:?}", k, v);
        let node_name = String::from(*reverse_node_lookup.get(k).unwrap());
        if coords.contains_key(&node_name) {
            println!("Have coord of {:?}, {:?}", node_name, coords.get(&node_name).unwrap());
        } else if relatives.contains_key(&node_name) {
            println!("Relatives: {:?}", relatives.get(&node_name).unwrap());
            let rel = relatives.get(&node_name).unwrap();
            let x1y1 = coords.get(&rel.2).unwrap();
            let x2 = x1y1.0 + rel.0;
            let y2 = x1y1.1 + rel.1;
            coords.insert(String::from(&node_name), (x2, y2));
            println!("Found {:?} {x2} {y2}", &node_name);
        } else if betweens.contains_key(&node_name) {
            println!("Betweens: {:?}", betweens.get(&node_name).unwrap());
            let bet = betweens.get(&node_name).unwrap();
            let x1y1 = coords.get(&bet.0).unwrap();
            let x2y2 = coords.get(&bet.1).unwrap();
            let x3 = (x1y1.0 + x2y2.0) / 2;
            let y3 = (x1y1.1 + x2y2.1) / 2;
            coords.insert(String::from(&node_name), (x3, y3));
            println!("Found {:?} {x3} {y3}", &node_name)
        }
    }

    let shovel = coords.get(&String::from("SHOVEL")).unwrap();
    println!("{:?}", shovel);

    let mut sorted_coords: Vec<_> = coords.iter().collect();
    sorted_coords.sort_by(|a, b| b.1.1.cmp(&a.1.1));
    

    for c in sorted_coords {
        println!("{:?},{:?},{:?}", c.0, c.1.0, c.1.1);
    }

    for n in nodes {
        if !coords.contains_key(&n.0) {
            println!("missing {:?}", n.0);
        }
    }



}

fn add_node(node_name: &String, nodes: &mut HashMap<String, NodeIndex>, g: &mut Graph<(), ()>) -> () {
    if !nodes.contains_key(node_name) {
        let res = g.add_node(());
        nodes.insert(String::from(node_name), res);

    }
}


fn add_edge(n1: &String, n2: &String, nodes: &HashMap<String, NodeIndex>, g: &mut Graph<(), ()>) -> () {
    let i1 = nodes.get(n1).unwrap();
    let i2 = nodes.get(n2).unwrap();
    println!("adding edge: {n1} {:?} {n2} {:?}", i1, i2);

    g.add_edge(*i1, *i2, ());
}