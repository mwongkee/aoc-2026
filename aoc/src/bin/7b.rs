use std::{collections::HashSet, fs, os::fd::IntoRawFd};
use petgraph::{Undirected, graph::{Graph, NodeIndex, UnGraph}};
use std::collections::HashMap;
use regex::Regex;
use petgraph::algo::dijkstra;
use faer::sparse::*;

fn main() {

    let mut g = Graph::<(), ()>::default();
    let mut edges: Vec<(String, String)> = Vec::new();

    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let mut relatives: HashMap<String, (i32, i32, String)> = HashMap::new();
    let mut betweens: HashMap<String, (String, String)> = HashMap::new();
    let mut nodes: HashMap<String, NodeIndex> = HashMap::new();

    // let mut x_triplets: Vec<(i32, i32, f64)> = Vec::new();
    let mut x_triplets: Vec<Triplet<usize, usize, f64>> = Vec::new();
    // let mut y_triplets: Vec<(i32, i32, f64)> = Vec::new();
    let mut y_triplets: Vec<Triplet<usize, usize, f64>> = Vec::new();
    let mut x_b: Vec<(usize, f64)> = Vec::new();
    let mut y_b: Vec<(usize, f64)> = Vec::new();
    let mut col_nums: HashMap<String, i32> = HashMap::new();

    g.add_node(());
    g.add_edge(NodeIndex::from(0), NodeIndex::from(0),());

    let coords_re = Regex::new(r"([A-Z]*) is at (\d+),(\d+)").unwrap();
    let relatives_re = Regex::new(r"([A-Z]*) is ([-+]\d+),([-+]\d+) from ([A-Z]*)").unwrap();
    let betweens_re = Regex::new(r"([A-Z]*) is between ([A-Z]*) and ([A-Z]*)").unwrap();

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/7a.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();

    let mut eq_num = 0;

    for line in lines {
        if let Some(crds) = coords_re.captures(&line) {
            println!("{:?} {:?}", line, crds);
            let f1 = crds.get(1).unwrap().as_str();
            let f2 = crds.get(2).unwrap().as_str().parse::<i32>().unwrap();
            let f3 = crds.get(3).unwrap().as_str().parse::<i32>().unwrap();
            coords.insert(String::from(f1), (f2, f3));

            let col_num = get_col_num(&String::from(f1), &mut col_nums);
            x_triplets.push(Triplet::new(eq_num, col_num, 1 as f64));
            y_triplets.push(Triplet::new(eq_num, col_num, 1 as f64));
            x_b.push((eq_num, f2 as f64));
            y_b.push((eq_num, f3 as f64));
            eq_num += 1;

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

            let col_num = get_col_num(&String::from(f1), &mut col_nums);
            let col_num_rel = get_col_num(&String::from(f4), &mut col_nums);
            // x_triplets.push((eq_num, col_num, 1 as f64));
            // x_triplets.push((eq_num, col_num_rel, -1 as f64));
            // y_triplets.push((eq_num, col_num, 1 as f64));
            // y_triplets.push((eq_num, col_num_rel, -1 as f64));


            x_triplets.push(Triplet::new(eq_num, col_num, 1 as f64));
            x_triplets.push(Triplet::new(eq_num, col_num_rel, -1 as f64));
            y_triplets.push(Triplet::new(eq_num, col_num, 1 as f64));
            y_triplets.push(Triplet::new(eq_num, col_num_rel, -1 as f64));

            x_b.push((eq_num, f2 as f64));
            y_b.push((eq_num, f3 as f64));
            eq_num += 1;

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

            let col_num = get_col_num(&String::from(f1), &mut col_nums);
            let col_num_rel1 = get_col_num(&String::from(f2), &mut col_nums);
            let col_num_rel2 = get_col_num(&String::from(f3), &mut col_nums);
            // x_triplets.push((eq_num, col_num, 1 as f64));
            // x_triplets.push((eq_num, col_num_rel1, -0.5 as f64));
            // x_triplets.push((eq_num, col_num_rel2, -0.5 as f64));
            // y_triplets.push((eq_num, col_num, 1 as f64));
            // y_triplets.push((eq_num, col_num_rel1, -0.5 as f64));
            // y_triplets.push((eq_num, col_num_rel2, -0.5 as f64));


            x_triplets.push(Triplet::new(eq_num, col_num, 1 as f64));
            x_triplets.push(Triplet::new(eq_num, col_num_rel1, -0.5 as f64));
            x_triplets.push(Triplet::new(eq_num, col_num_rel2, -0.5 as f64));
            y_triplets.push(Triplet::new(eq_num, col_num, 1 as f64));
            y_triplets.push(Triplet::new(eq_num, col_num_rel1, -0.5 as f64));
            y_triplets.push(Triplet::new(eq_num, col_num_rel2, -0.5 as f64));


            x_b.push((eq_num, 0 as f64));
            y_b.push((eq_num, 0 as f64));
            eq_num += 1;

        } else {
            println!("Couldn't match");
        }
    }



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

    println!("x_triplets");
    println!("{:?}", x_triplets);
    println!("x_b");
    println!("{:?}", x_b);

    let m = x_triplets.len();
    let n = col_nums.len();

    println!("num_eqs:{},  num_cols: {}", x_triplets.len(), col_nums.len());

    let mut triplets: &[Triplet<usize, usize, f64>]  = x_triplets.as_slice().try_into().unwrap();

    let Ax = SparseColMat::<usize, f64>::try_new_from_triplets(m, n, triplets
    );

    let Ax = match Ax {
        Ok(Ax) => Ax,
        Err(err) => match err {
            CreationError::Generic(err) => {
                panic!("some of the provided indices were invalid.")
            },
            CreationError::OutOfBounds { row, col } => {
                panic!("some of the provided indices were invalid.")
            }
        },
    };

    println!("{:?}", Ax);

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


fn get_col_num(col_name: &String, col_nums: &mut HashMap<String, i32>) -> usize {
    let ind = match col_nums.get(col_name) {
        Some(col_index) => *col_index,
        None => {
            let i = col_nums.len();
            col_nums.insert(String::from(col_name), i as i32);
            i as i32

        }
    };
    return ind as usize;
}