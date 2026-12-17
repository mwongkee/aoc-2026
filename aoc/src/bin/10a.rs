use std::fs;
use petgraph::{Undirected, graph::{Graph, Node, NodeIndex, UnGraph}};
use std::collections::HashMap;
use petgraph::algo::dijkstra;

fn main() {
    let content_str = fs::read_to_string("inputs/10a.txt").expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();
    let mut num_rows: Vec<usize> = Vec::new();
    let mut num_cols: Vec<usize> = Vec::new();

    let mut ats: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut ss: Vec<Vec<(usize, usize)>> = Vec::new();

    num_rows.push(0);
    ats.push(Vec::new());
    ss.push(Vec::new());

    let mut characters: Vec<HashMap<(usize, usize), char>> = Vec::new();
    let mut offset = 0;

    let mut prob_num = 0;
    for (i, row) in lines.iter().enumerate() {
        if row.len() == 0 {
            prob_num += 1;
            num_rows.push(0);
            ats.push(Vec::new());
            ss.push(Vec::new());
            offset = i+1;
            continue;
        }
        let mut nr = num_rows.get_mut(prob_num).unwrap();
        *nr += (1 as usize);
        if num_cols.len() < prob_num + 1 {
            num_cols.push(row.len());
        }
        if characters.len() < prob_num + 1 {
             let mut charmap: HashMap<(usize, usize), char> = HashMap::new();
             characters.push(charmap);
        }
        for (j, val) in row.chars().enumerate() {
            let a = characters.get_mut(prob_num).unwrap();
            a.insert((i - offset, j), val);
            
            if val == '@' {
                ats.get_mut(prob_num).unwrap().push((i - offset, j));
            }

            
            if val == 'S' {
                ss.get_mut(prob_num).unwrap().push((i - offset, j));
            }
        }
    }
    println!("{:?}, {:?}", num_rows, num_cols);

    let mut prod: i64 = 1;
    for prob in 0..num_rows.len() {
        let nr = num_rows.get(prob).unwrap();
        let nc = num_cols.get(prob).unwrap();
        let g = build_graph(characters.get(prob).unwrap(),
        nr, nc);

        let ats_n = ats.get(prob).unwrap();
        let ss_n = ss.get(prob).unwrap();

        let mut answer = 0;
        for i in 0..ats_n.len() {
            let at_i = ats_n.get(i).unwrap();
            let s_i = ss_n.get(i).unwrap();
            let dist = dijkstra(&g, nodeind(at_i.0, at_i.1, *nr, *nc), None, |_| 1);
            let d_i = dist.get(&nodeind(s_i.0, s_i.1, *nr, *nc)).unwrap();
            answer += d_i;
        }
        println!("answer:{answer}");
        prod *= answer;
    }
    println!("prod:{prod}");
    
}

fn build_graph(chars: &HashMap<(usize, usize), char>, nrows: &usize, ncols: &usize) -> Graph<(), (), Undirected> {
    let mut g: Graph<(), (), Undirected> = UnGraph::<(), ()>::default();

    for _ in 0..(nrows * ncols) {
        g.add_node(());
    }

    println!("{nrows} {ncols} {:?}", chars);

    println!("chars: {:?}", chars);
    for i in 0..*nrows {
        for j in 0..*ncols {
            println!("{i} {j}");
            let val = chars.get(&(i, j)).unwrap();
            if *val == '#' { continue }

            let up = if i == 0 { '#' } else { *chars.get(&(i-1, j)).unwrap() };
            let down = if i == nrows-1 { '#' } else { *chars.get(&(i+1, j)).unwrap() };
            let left = if j == 0 { '#' } else { *chars.get(&(i, j-1)).unwrap() };
            let right = if j == ncols-1 { '#' } else { *chars.get(&(i, j+1)).unwrap() };
            
            if up != '#' {
                g.update_edge(nodeind(i, j, *nrows, *ncols), nodeind(i-1, j, *nrows, *ncols), ());
            }
            if down != '#' {
                g.update_edge(nodeind(i, j, *nrows, *ncols), nodeind(i+1, j, *nrows, *ncols), ());
            }
            if left != '#' {
                g.update_edge(nodeind(i, j, *nrows, *ncols), nodeind(i, j-1, *nrows, *ncols), ());
            }
            if right != '#' {
                g.update_edge(nodeind(i, j, *nrows, *ncols), nodeind(i, j+1, *nrows, *ncols), ());
            }
        }
    }

    return g
}

fn nodeind(i: usize, j: usize, nrows: usize, ncols: usize) -> NodeIndex {
    return NodeIndex::from((i * ncols + j) as u32);
}