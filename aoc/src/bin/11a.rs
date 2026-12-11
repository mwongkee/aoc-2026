use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, EdgeIndex, EdgeReference, UnGraph}, visit::EdgeRef};
use std::collections::HashMap;
use regex::Regex;
use petgraph::algo::connected_components;

fn main() {


    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/11a.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();

    let add_re = Regex::new(r"acc = acc \+ ([+-]?\d*)(.*)").unwrap();
    let sub_re = Regex::new(r"acc = ([+-]?\d*) - acc(.*)").unwrap();
    let cond_re = Regex::new(r" if acc ([<>]) ([+-]?\d*)").unwrap();
    // let cond_re = Regex::new(r" if acc ([<>])(.*)").unwrap();
    // let cond_re = Regex::new("\s*if acc ([<>]) ([-]?\d*)").unwrap();
    // let cond_re = Regex::new("if acc ([<>]) ([-]?\d*)").unwrap();

    let mut acc: i64 = 2026;


    for line in lines {
        if let Some(mtch) = add_re.captures(&line) {
                let f1 = mtch.get(1).unwrap().as_str().parse::<i64>().unwrap();
                let f2 = mtch.get(2).unwrap().as_str();
                if f2.len() > 0 {
                    if let Some(cond) = cond_re.captures(&f2) {
                        let c1 = cond.get(1).unwrap().as_str();
                        let c2 = cond.get(2).unwrap().as_str().parse::<i64>().unwrap();
                        // println!("cond {:?} {:?}", c1, c2);

                        if c1 == ">" && acc > c2 {
                            acc += f1;
                        } else if c1 == "<" && acc < c2 {
                            acc += f1;
                        }
                    }
                } else {
                    acc += f1;
                }

                println!("add: {:?} {:?}", line, acc);
        }


        if let Some(mtch) = sub_re.captures(&line) {
                let f1 = mtch.get(1).unwrap().as_str().parse::<i64>().unwrap();
                let f2 = mtch.get(2).unwrap().as_str();
                if f2.len() > 0 {
                    if let Some(cond) = cond_re.captures(&f2) {
                        let c1 = cond.get(1).unwrap().as_str();
                        let c2 = cond.get(2).unwrap().as_str().parse::<i64>().unwrap();
                        // println!("cond {:?} {:?}", c1, c2);

                        if c1 == ">" && acc > c2 {
                            acc = f1 - acc;
                        } else if c1 == "<" && acc < c2 {
                            acc = f1 - acc;
                        }
                    }
                } else {
                    acc = f1 - acc;
                }

                println!("sub: {:?} -> {:?}", line, acc);
        }


    }

    println!("final: {acc}");
}