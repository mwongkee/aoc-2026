use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, UnGraph}};
use std::collections::HashMap;
use regex::Regex;

fn main() {

    let mut g = UnGraph::<(), ()>::default();
    let mut edges: Vec<(String, String)> = Vec::new();

    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let mut relatives: HashMap<String, (i32, i32, String)> = HashMap::new();
    let mut betweens: HashMap<String, (String, String)> = HashMap::new();


    let coords_re = Regex::new(r"([A-Z]*) is at (\d+),(\d+)").unwrap();
    let relatives_re = Regex::new(r"([A-Z]*) is ([-+]\d+),[-+](\d+) from ([A-Z]*)").unwrap();
    let betweens_re = Regex::new(r"([A-Z]*) is between ([A-Z]*) and ([A-Z]*)").unwrap();

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/7a_test.txt")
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
        }
        else if let Some(btws) = betweens_re.captures(&line) {
            println!("{:?} {:?}", line, btws);
            let f1 = btws.get(1).unwrap().as_str();
            let f2 = btws.get(2).unwrap().as_str();
            let f3 = btws.get(3).unwrap().as_str();
            betweens.insert(String::from(f1), (String::from(f2), String::from(f3)));
            edges.push((String::from(f1), String::from(f2)));
            edges.push((String::from(f1), String::from(f3)));
        } else {
            println!("Couldn't match");
        }
    }


    println!("coords");
    for coord in coords {
        println!("{:?}", coord);
    }

    println!("rels");
    for rel in relatives {
        println!("{:?}", rel);
    }

    println!("betweens");
    for bet in betweens {
        println!("{:?}", bet);
    }

    println!("edges");
    for edge in edges {
        println!("{:?}", edge);
    }

}

