use std::{collections::HashSet, fs, hash::Hash};
use petgraph::graph::{Graph, Node, NodeIndex, UnGraph};
use std::collections::HashMap;
use regex::Regex;
use petgraph::algo::dijkstra;

fn main () {
    let rooms = parse();
    let room_names: HashSet<char> = rooms.keys().map(|x| x.0).collect();
    let ncols = rooms.values().flat_map(|x| (*x).keys()).map(|x| x.0 ).max().unwrap() + 1;
    println!("{ncols}");

    let mut distance_map: HashMap<(char, i32), HashMap<(usize, usize, usize, usize), i32>> = HashMap::new();
    for room_name in room_names.iter() {
        let room_map = rooms.get(&(*room_name, 1)).unwrap();
        let room_perms = reduce_room(room_map, ncols);

        println!("Reduced {room_name} -> {:?}", room_perms);
    }
}

fn parse() -> HashMap<(char, i32), HashMap<(usize, usize), char>> {
    let content_str = fs::read_to_string("inputs/12a_test.txt").expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();


    let room_re = Regex::new(r#"Room "([a-zA-Z0-9])":"#).unwrap();
    let mut rooms: HashMap<(char, i32), HashMap<(usize, usize), char>> = HashMap::new();

    let mut current_room = ' ';
    let mut current_section = 0;
    let mut section_row = 0;
    let mut ncols = 0;

    let mut room_names: Vec<char> = Vec::new();

    for line in lines {
        println!("{:?}", line);

        if let Some(room) = room_re.captures(&line) {
            let room_char: Vec<char> = room.get(1).unwrap().as_str().chars().collect();
            current_room = room_char[0];
            room_names.push(current_room);
            current_section = -1;
            section_row = 0;
            rooms.insert((current_room, 0), HashMap::new());
            rooms.insert((current_room, 1), HashMap::new());
        } else if line.len() == 0 {
            current_section += 1;
            section_row = 0;
        } else {
            let mut room_map = rooms.get_mut(&(current_room, current_section)).unwrap();
            if ncols == 0 {
                ncols = line.len();
            }

            for (i, c) in line.chars().enumerate() {
                (*room_map).insert((section_row, i), c);
            }
            section_row += 1;
        }
    }

    return rooms
}

fn reduce_room(room_map: &HashMap<(usize, usize), char>, ncols: usize) -> HashMap<(usize, usize, usize, usize), i32>  {
    let mut g = UnGraph::<(), ()>::default();
    for _ in 0..(ncols * ncols) {
        g.add_node(());
    }

    let mut perimeters: HashSet<NodeIndex> = HashSet::new();

    for i in 0..ncols {
        for j in 0..ncols {
            let val = room_map.get(&(i, j)).unwrap();
            if *val == '#' { continue }
            let left = if j == 0 { '#' } else { *room_map.get(&(i, j-1)).unwrap() };
            let right = if j == (ncols -1) { '#' } else { *room_map.get(&(i, j+1)).unwrap() };
            let up = if i == 0 { '#' } else { *room_map.get(&(i-1, j)).unwrap() };
            let down = if i == (ncols -1) { '#' } else { *room_map.get(&(i+1, j)).unwrap() };

            if up != '#' {
                g.update_edge(nodeind(i, j, ncols, ncols), nodeind(i-1, j, ncols, ncols), ());
            }
            if down != '#' {
                g.update_edge(nodeind(i, j, ncols, ncols), nodeind(i+1, j, ncols, ncols), ());
            }
            if left != '#' {
                g.update_edge(nodeind(i, j, ncols, ncols), nodeind(i, j-1, ncols, ncols), ());
            }
            if right != '#' {
                g.update_edge(nodeind(i, j, ncols, ncols), nodeind(i, j+1, ncols, ncols), ());
            }

            if i==0 || i == (ncols-1) || j == 0 || j == (ncols-1) {
                perimeters.insert(nodeind(i, j, ncols, ncols));
            }
        }
    }

    let mut room_perms: HashMap<(usize, usize, usize, usize), i32> = HashMap::new();
    // println!("perimeters:{:?}", perimeters);
    for p in perimeters.iter() {
        let p_coords = ind2coord(*p, ncols);
        let d1 = dijkstra(&g, *p, None, |_| 1);
        // println!("{:?} {:?}", p, d1);
        for (ind, dist) in d1 {
            if perimeters.contains(&ind) && *p != ind && p.index() < ind.index() {
                let ind_coords = ind2coord(ind, ncols);
                room_perms.insert((p_coords.0, p_coords.1, ind_coords.0, ind_coords.1), dist);
            }
        }
    }
    return room_perms
}

fn nodeind(i: usize, j: usize, nrows: usize, ncols: usize) -> NodeIndex {
    return NodeIndex::from((i * ncols + j) as u32)
}

fn ind2coord(ind: NodeIndex, ncols: usize) -> (usize, usize) {
    let row = ind.index() / ncols;
    let col = ind.index() - (row * ncols);
    return (row, col)
}