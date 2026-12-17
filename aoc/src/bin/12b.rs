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

    let mut distance_map: HashMap<(char, i64), HashMap<(usize, usize, usize, usize), i64>> = HashMap::new();
    for room_name in room_names.iter() {
        let room_map = rooms.get(&(*room_name, 1)).unwrap();
        let room_perms = reduce_room(room_map, ncols);
        distance_map.insert((*room_name, 0), room_perms);
    }

    for level in 1..=9 {
        for room_name in room_names.iter() {
            if level == 9 && *room_name != 'T' { continue }
            println!("{level} {room_name}");
            let res = solve_room(*room_name, level, &rooms, ncols,  &distance_map);
            distance_map.insert((*room_name, level), res);
        }
    }
    println!("distance_map: {:?}", distance_map.get(&('T', 9)).unwrap());
}

fn tile_subrooms(room_map: &HashMap<(usize, usize), char>, distance_map: &HashMap<(char, i64), HashMap<(usize, usize, usize, usize), i64>>, 
     level: i64, ncols:usize) -> HashMap<(usize, usize, usize, usize), i64> {
       let mut room_perms: HashMap<(usize, usize, usize, usize), i64> = HashMap::new();


        for i in 0..ncols {
            for j in 0..ncols {
                let sub_room = room_map.get(&(i, j)).unwrap();
                // println!("{i}, {j} {level}");
                let sub_distance_map = distance_map.get(&(*sub_room, level - 1)).unwrap();
                for (coords, dist) in sub_distance_map {
                    let i1 = coords.0 + i*(ncols.pow(level as u32));
                    let j1 = coords.1 + j*(ncols.pow(level as u32));
                    let i2 = coords.2 + i*(ncols.pow(level as u32));
                    let j2 = coords.3 + j*(ncols.pow(level as u32));

                    room_perms.insert((i1, j1, i2, j2), *dist);
                }
            }
        }
        return room_perms
}

fn get_nodes(edges: &HashMap<(usize, usize, usize, usize), i64>) -> HashMap<(usize, usize), usize> {
    let mut res: HashMap<(usize, usize), usize> = HashMap::new();
    for (edge, _) in edges {
        if !res.contains_key(&(edge.0, edge.1)) {
            res.insert((edge.0, edge.1), res.len());
        }
        if !res.contains_key(&(edge.2, edge.3)) {
            res.insert((edge.2, edge.3), res.len());
        }
    }
    return res
}

fn invert_map(room_nodes: &HashMap<(usize, usize), usize>) -> HashMap<usize, (usize, usize)> {
    let mut res: HashMap<usize, (usize, usize)> = HashMap::new();
    for (k, v) in room_nodes.iter() {
        res.insert(*v, *k);
    }
    return res
}

fn solve_room(room_name: char, level: i64, 
    rooms: &HashMap<(char, i64), HashMap<(usize, usize), char>>, 
    ncols: usize,
    distance_map: &HashMap<(char, i64), HashMap<(usize, usize, usize, usize), i64>>) -> HashMap<(usize, usize, usize, usize), i64>{
        let room_map = rooms.get(&(room_name, 0)).unwrap();

        let mut tiled = tile_subrooms(room_map, distance_map, level, ncols);
        let room_nodes = get_nodes(&tiled);
        connect_subrooms(&mut tiled, &room_nodes, ncols, level);

        let res = collapse_subrooms(&tiled, &room_nodes, ncols, level);


        return res
}

fn collapse_subrooms(tiles: &HashMap<(usize, usize, usize, usize), i64>, 
    room_nodes: &HashMap<(usize, usize), usize>,
    ncols: usize, level: i64) -> HashMap<(usize, usize, usize, usize), i64> {

    let reverse_room_nodes = invert_map(&room_nodes); 

    let mut room_g = UnGraph::<(), (i64)>::default();
    let mut room_perimeters: HashSet<NodeIndex> = HashSet::new();
    for _ in room_nodes.iter() {
        room_g.add_node(());
    }

    for (edge, dist) in tiles.iter() {
        let c1 = (edge.0, edge.1);
        let c2 = (edge.2, edge.3);
        
        let n1 = NodeIndex::from(*room_nodes.get(&c1).unwrap() as u32);
        if c1.0 == 0 || c1.0 == (ncols.pow((level+1) as u32) -1) || c1.1 == 0 || c1.1 == (ncols.pow((level+1) as u32) -1) {
            room_perimeters.insert(n1);
        }

        let n2 = NodeIndex::from(*room_nodes.get(&c2).unwrap() as u32);
        if c2.0 == 0 || c2.0 == (ncols.pow((level+1) as u32) -1) || c2.1 == 0 || c2.1 == (ncols.pow((level+1) as u32) -1) {
            room_perimeters.insert(n2);
        }

        room_g.add_edge(n1, n2, *dist);
    }

    let mut res: HashMap<(usize, usize, usize, usize), i64> = HashMap::new();
    for p in room_perimeters.iter() {
        let p_coords = reverse_room_nodes.get(&p.index()).unwrap();
        let d1 = dijkstra(&room_g, *p, None, |e| *e.weight());
        for (ind, dist) in d1 {
            if room_perimeters.contains(&ind) && *p != ind && p.index() <= ind.index() {
                let ind_coords = reverse_room_nodes.get(&ind.index()).unwrap();
                res.insert((p_coords.0, p_coords.1, ind_coords.0, ind_coords.1), dist);
            }
        }
    }


    return res

}

fn connect_subrooms(tiled: &mut HashMap<(usize, usize, usize, usize), i64>, room_nodes: &HashMap<(usize, usize), usize>, ncols: usize, level: i64) {
    for (c1, _) in room_nodes.iter() {
        let c2 = (c1.0 + 1, c1.1);
        let c3 = (c1.0, c1.1 + 1);
        if room_nodes.contains_key(&c2) {
            tiled.insert((c1.0, c1.1, c2.0, c2.1), 1);
        }
        if room_nodes.contains_key(&c3) {
            tiled.insert((c1.0, c1.1, c3.0, c3.1), 1);
        }
    }

    // for i in 0..ncols.pow((level+1) as u32) {
    //     for j in 1..ncols {
    //         let rowcol = j * ncols.pow((level) as u32);
    //         let c1 = (rowcol, i);
    //         let c2 = (rowcol-1, i);
    //         if room_nodes.contains_key(&c1) && room_nodes.contains_key(&c2) {
    //             tiled.insert((c1.0, c1.1, c2.0, c2.1), 1);
    //         }

    //         let c3 = (i, rowcol);
    //         let c4 = (i, rowcol - 1);
    //         if room_nodes.contains_key(&c3) && room_nodes.contains_key(&c4) {
    //             tiled.insert((c3.0, c3.1, c4.0, c4.1), 1);
    //         }
    //     }
    // }
}

fn parse() -> HashMap<(char, i64), HashMap<(usize, usize), char>> {
    let content_str = fs::read_to_string("inputs/12a.txt").expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();


    let room_re = Regex::new(r#"Room "([a-zA-Z0-9])":"#).unwrap();
    let mut rooms: HashMap<(char, i64), HashMap<(usize, usize), char>> = HashMap::new();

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

fn reduce_room(room_map: &HashMap<(usize, usize), char>, ncols: usize) -> HashMap<(usize, usize, usize, usize), i64>  {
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

    let mut room_perms: HashMap<(usize, usize, usize, usize), i64> = HashMap::new();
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