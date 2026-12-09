use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, UnGraph}};
use std::collections::HashMap;
use regex::Regex;
use petgraph::algo::dijkstra;
use plotters::prelude::*; 

fn main() {
    let seed: String = String::from("bdmwrvhq");
    let start: usize = 1514;
    let length: usize = 16;

    let mut buffer: String = String::from(seed);

    for i in 0..100 {
        let cp = buffer[i..2*i+1].chars().rev().collect::<String>();
        buffer.push_str(&cp);

        if buffer.len() >= start + length {
            break;
        }

    }
    let password = buffer[(start-1)..(start+length-1)].chars().collect::<String>();
    println!("Result:{:?}", password);

    let mut length = 8;
    for i in (1 as i64)..1000000 {
        length += i;
        println!("{i} {length}");
        if length >= 100000000000000 {
            break;
        }

    }

}

