use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, UnGraph}};
use std::collections::HashMap;
use regex::Regex;

fn main() {


    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/9b_test.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();
    let nrows = lines.len();
    let ncols = lines[0].len();

    let mut traces: HashMap<(usize, usize), char> = HashMap::new();

    println!("{:?}", lines);
    println!("{nrows}x{ncols}");

    for (i, row) in lines.iter().enumerate() {
        for (j, val) in row.chars().enumerate() {
            traces.insert((i, j), val);
        }
    }

    for n_sweeps in 0..10000 {
        let updates = sweep(nrows, ncols, &mut traces);
        println!("{n_sweeps}->{updates}");
        if updates == 0 { break }

    }

    let mut cost = 0;

    for i in 0..nrows {
        let mut row: Vec<char> = Vec::new();
        for j in 0..ncols {
            let val = *traces.get(&(i, j)).unwrap();
            row.push(val);

            if val == '|' { 
                cost += 2 * (1 + i + 1000 * j);
            } else if val == '-' {
                cost +=  3 * (1 + i + 1000 * j);
            } else if val == 'F' {
                cost += 5 * ( 1 + i + 1000 * j);
            } else if val == '7' {
                cost += 7 * (1 + i + 1000 * j);
            } else if val == 'L' {
                cost += 11 * (1 + i + 1000 * j);
            } else if val == 'J' {
                cost += 13 * (1 + i + 1000 * j);
            }

        }
        println!("{:?}", row);

    }
    println!("cost:{cost}");
}

fn sweep(nrows: usize, ncols: usize, traces: &mut HashMap<(usize, usize), char>) -> i32 {
    let mut updates = 0;

    println!("{:?}", traces);

    for i in 0..nrows {
        for j in 0..ncols {
            println!("{i} {j}");
            if *(traces.get(&(i, j)).unwrap()) != '.' { continue }; 


            let above = if i == 0  { 
                '#' 
            } else { 
                 *traces.get(&(i-1, j)).unwrap()
            };


            let below = if i == (nrows - 1)  { 
                '#' 
            } else { 
                 *traces.get(&(i+1, j)).unwrap()
            };


            let left = if j == 0  { 
                '#' 
            } else { 
                 *traces.get(&(i, j-1)).unwrap()
            };


            let right = if j == (ncols - 1)  { 
                '#' 
            } else { 
                 *traces.get(&(i, j+1)).unwrap()
            };

            let up_possible = if i == 0  { 
                false 
            } else { 
                let above = traces.get(&(i-1, j)).unwrap();
                *above == 'F' || *above == '7' || *above == '|' || *above == '.'  
            };
            let up_mandatory = if i == 0  { 
                false 
            } else { 
                let above = traces.get(&(i-1, j)).unwrap();
                *above == 'F' || *above == '7' || *above == '|'  
            };

            let down_possible = if i == (nrows - 1)  { 
                false 
            } else { 
                let above = traces.get(&(i+1, j)).unwrap();
                *above == 'L' || *above == 'J' || *above == '|' || *above == '.' 
            };
            let down_mandatory = if i == (nrows - 1)  { 
                false 
            } else { 
                let above = traces.get(&(i+1, j)).unwrap();
                *above == 'L' || *above == 'J' || *above == '|' 
            };


            let left_possible = if j == 0  { 
                false 
            } else { 
                let above = traces.get(&(i, j-1)).unwrap();
                *above == 'F' || *above == 'L' || *above == '-' || *above == '.'
            };
            let left_mandatory = if j == 0  { 
                false 
            } else { 
                let above = traces.get(&(i, j-1)).unwrap();
                *above == 'F' || *above == 'L' || *above == '-'
            };

            let right_possible = if j == (ncols - 1)  { 
                false 
            } else { 
                let above = traces.get(&(i, j+1)).unwrap();
                *above == '7' || *above == 'J' || *above == '-' || *above == '.'
            };
            let right_mandatory = if j == (ncols - 1)  { 
                false 
            } else { 
                let above = traces.get(&(i, j+1)).unwrap();
                *above == '7' || *above == 'J' || *above == '-'
            };

            if !up_possible && !left_possible || (right_mandatory && down_mandatory) {
                traces.insert((i, j), 'F');
                updates += 1;
            } else if !up_possible && !right_possible || (left_mandatory && down_mandatory) {
                traces.insert((i, j), '7');
                updates += 1;
            } else if !down_possible && !left_possible || (up_mandatory && right_mandatory) {
                traces.insert((i, j), 'L');
                updates += 1;
            } else if !down_possible && !right_possible || (up_mandatory && left_mandatory) {
                traces.insert((i, j), 'J');
                updates += 1;
            } else if !down_possible && !up_possible || (left_mandatory && right_mandatory) {
                traces.insert((i, j), '-');
                updates += 1;
            } else if !left_possible && !right_possible || (up_mandatory && down_mandatory) {
                traces.insert((i, j), '|');
                updates += 1;
            } 

        }
    }

    return updates;
}

//5318511926
//5318511926