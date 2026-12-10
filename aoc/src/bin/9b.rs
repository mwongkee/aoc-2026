use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, EdgeIndex, EdgeReference, UnGraph}, visit::EdgeRef};
use std::collections::HashMap;
use regex::Regex;
use petgraph::algo::connected_components;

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


    let mut g = UnGraph::<(), (i32)>::default();
    for i in 0..(nrows*ncols) {
        g.add_node(());
    }

    let mut gaps = 0;

    for i in 0..nrows {
        for j in 0..ncols {
            println!("print {i} {j}");
            let value = *traces.get(&(i, j)).unwrap();

            if value == '#' {
                gaps += 1;
            }

            if value == 'F' {
                println!("right, down");
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + j + 1) as u32), 2);
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i+1)*ncols + j) as u32), 2);
            } else if value == 'L' {
                println!("right, up");
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + j + 1) as u32), 2);
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i-1)*ncols + j) as u32), 2);
            } else if value == '7' {
                println!("left, down");
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + j - 1) as u32), 2);
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i+1)*ncols + j) as u32), 2);
            } else if value == 'J' {
                println!("left, up");
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + j - 1) as u32), 2);
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i-1)*ncols + j) as u32), 2);
            } else if value == '-' {
                println!("left, right");
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + j - 1) as u32), 2);
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + j + 1) as u32), 2);
            } else if value == '|' {
                println!("up, down");
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i+1)*ncols + j) as u32), 2);
                g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i-1)*ncols + j) as u32), 2);
            } else if value == '.' {
                let above = if i == 0 { '#' } else { *traces.get(&(i-1, j)).unwrap() };
                let below = if i == (nrows - 1) { '#' } else { *traces.get(&(i+1, j)).unwrap() };
                let left = if j == 0 { '#' } else { *traces.get(&(i, j-1)).unwrap() };
                let right = if j == (ncols - 1) { '#' } else { *traces.get(&(i, j+1)).unwrap() };

                if above == '.' || above == 'F' || above == '7' || above == '|' {
                    let weight = if above == '.' { 1 } else { 2 };
                    g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i-1)*ncols + j) as u32), weight);
                }
                if below == '.' || below == 'J' || below == 'L' || below == '|' {
                    let weight = if below == '.' { 1 } else { 2 };
                    g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from(((i+1)*ncols + j) as u32), weight);
                }
                if left == '.' || left == 'L' || left == 'F' || left == '-' {
                    let weight = if left == '.' { 1 } else { 2 };
                    g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + (j-1)) as u32), weight);
                }
                if right == '.' || right == '7' || right == 'J' || right == '-' {
                    let weight = if right == '.' { 1 } else { 2 };
                    g.update_edge(NodeIndex::from((i*ncols + j) as u32), NodeIndex::from((i*ncols + (j+1)) as u32), weight);
                }
            }
        }
    }
    println!("{:?}", g);

    let target_cc = 1 + gaps;

    for sn in 0..2 {

        let mut to_remove: Vec<EdgeIndex> = Vec::new();

        for idx in g.node_indices() {
            // println!("idx:{:?}", idx);
            let edges: Vec<_> = g.edges(idx).collect();
            let n_edges = edges.len();

            println!("n_edge = {n_edges}");
            if n_edges > 2 {
                // println!("{:?}", edges);
                for edge in edges {
                    // println!("edgexx {:?}: {:?}->{:?} weight {:?}", edge.id(), edge.source(), edge.target(), edge.weight());
                    if *edge.weight() == 1 {
                        let mut g2 = g.clone();
                        g2[edge.id()] = 3;
                        let edges1: Vec<_> = g.edges(idx).collect();
                        let edges2: Vec<_> = g2.edges(idx).collect();


                        // println!("edges1 {:?}", edges1);
                        // println!("edges2 {:?}", edges2);

                        prune_edges(&mut g2);
                        if connected_components(&g2) > target_cc {
                            println!("connecting {:?} {:?}->{:?} would break up circuit", edge.id(), edge.source(), edge.target());
                            to_remove.push(edge.id());
                        }
                    }
                }
            }
        }        

        if to_remove.len() == 0 {
            println!("done");
            break;
        }

        for rem in to_remove {
            g.remove_edge(rem);
        }

        let cc = connected_components(&g);
        if cc > target_cc {
            break;
        }

        graph2traces(nrows, ncols, &g);

        // println!("CC = {cc}");

         
    }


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


fn prune_edges(g: &mut Graph<(), i32, Undirected>) {
    let mut to_remove: Vec<EdgeIndex> = Vec::new();
    for idx in g.node_indices() {
        let edges: Vec<_> = g.edges(idx).collect();
        let n_edges = edges.len();
        if n_edges > 2 {

            let w2: Vec<_> = edges.iter().filter(|x| *x.weight() > 1).collect();
            if w2.len() == 2 {
                for edge in edges {
                    // println!("edge {:?}: {:?}->{:?} weight {:?}", edge.id(), edge.source(), edge.target(), edge.weight());
                    if *edge.weight() == 1 {
                        to_remove.push(edge.id());
                    }

                }
            }
        }
    }

    println!("pruning:{:?}", to_remove);

    for e in to_remove {
        g.remove_edge(e);
    }
}


fn idx2rowcol(idx: NodeIndex, nrows: usize, ncols: usize) -> (usize, usize) {
    let row_num = idx.index() / ncols;
    let col_num = idx.index() - (row_num * ncols);
    return (row_num, col_num)
}

fn edge2dir(edge: EdgeReference<'_, i32>, nrows: usize, ncols: usize) -> char {
    let source = idx2rowcol(edge.source(), nrows, ncols);
    let target = idx2rowcol(edge.target(), nrows, ncols);
    println!("source:{:?} target:{:?}", source, target);

    let dy = (target.0 as i32) - (source.0 as i32);
    let dx = (target.1 as i32) - (source.1 as i32);
    println!("dx:{dx} dy:{dy}");

    let dir = if dx == 1 {
        'R'
    } else if dx == -1 {
        'L'
    } else if dy == -1 {
        'U'
    } else if dy == 1 {
        'D'
    } else {
        '?'
    };
    return dir

}

fn edges2char(edges: Vec<EdgeReference<'_, i32>>, nrows: usize, ncols: usize) -> char {
    let n_edges = edges.len();
    if n_edges == 0 {
        return '#'
    } else if n_edges > 2 {
        return '.'
    } else if n_edges == 2 {
        let mut edge_dirs: HashSet<char> = HashSet::new();
        println!("{:?}", edges[0]);
        println!("{:?}", edges[1]);
        edge_dirs.insert(edge2dir(edges[0], nrows, ncols));
        edge_dirs.insert(edge2dir(edges[1], nrows, ncols));
        println!("edge dirs {:?}", edge_dirs);
        
        let node_char = if edge_dirs.contains(&'L') && edge_dirs.contains(&'R') {
            '-'
        } else if edge_dirs.contains(&'R') && edge_dirs.contains(&'D') {
            'F'
        } else if edge_dirs.contains(&'U') && edge_dirs.contains(&'D') {
            '|'
        } else if edge_dirs.contains(&'U') && edge_dirs.contains(&'R') {
            'L'
        } else if edge_dirs.contains(&'L') && edge_dirs.contains(&'D') {
            '7'
        } else if edge_dirs.contains(&'L') && edge_dirs.contains(&'U') {
            'J'
        } else {
            '?'
        };
        return node_char
    } else {
        return '?'
    }
    
}

fn graph2traces(nrows: usize, ncols: usize, g: &Graph<(), i32, Undirected>)  {
    println!("graph2traces");
    for idx in g.node_indices() {

        println!("idx:{:?}", idx2rowcol(idx, nrows, ncols));
        let edges: Vec<_> = g.edges(idx).collect();
        println!("{:?}", edges.len());
        // for edge in edges {
        //     println!("{:?}->{:?} {:?}", idx2rowcol(edge.source(), nrows, ncols), idx2rowcol(edge.target(), nrows, ncols), edge2dir(edge, nrows, ncols));
        // }
        println!("char:{:?}", edges2char(edges, nrows, ncols));
    }

}
// fn graph2traces(nrows: usize, ncols: usize, traces: &mut HashMap<(usize, usize), char>)  {
// fn draw(g: &mut Graph<(), i32, Undirected>) {

// // fn draw(nrows: usize, ncols: usize, traces: &mut HashMap<(usize, usize), char>)  {
//     let mut traces: HashMap<(usize, usize), char> = HashMap::new();

//     // populate traces

//     for i in 0..num_rows {
//         for j in 0..num_cols {
    //     }

    //     return '?'
    // } else {
    //     return '?'
    // }
    
// }

// fn graph2traces(nrows: usize, ncols: usize, g: &Graph<(), i32, Undirected>)  {
//     println!("graph2traces");
//     for idx in g.node_indices() {

//         println!("idx:{:?}", idx2rowcol(idx, nrows, ncols));
//         let edges: Vec<_> = g.edges(idx).collect();
//         for edge in edges {
//             println!("{:?}->{:?} {:?}", idx2rowcol(edge.source(), nrows, ncols), idx2rowcol(edge.target(), nrows, ncols), edge2dir(edge, nrows, ncols));

//         }
//     }

// }
// fn graph2traces(nrows: usize, ncols: usize, traces: &mut HashMap<(usize, usize), char>)  {
// fn draw(g: &mut Graph<(), i32, Undirected>) {

// // fn draw(nrows: usize, ncols: usize, traces: &mut HashMap<(usize, usize), char>)  {
//     let mut traces: HashMap<(usize, usize), char> = HashMap::new();

//     // populate traces

//     for i in 0..num_rows {
//         for j in 0..num_cols {
//             let mut row: Vec<char> = Vec::new();
//             let val = od

//         }
//     }

// }