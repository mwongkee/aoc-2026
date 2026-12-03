use std::fs;
use std::collections::HashSet;
fn main() {

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/3b.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();


    println!("{:?}", lines);
    let rows = lines.len();
    let cols = lines.get(0).expect("expected line").len();
    println!("{rows}x{cols}");

    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    let mut squares: HashSet<((i32, i32), (i32, i32), (i32, i32), (i32, i32))> = HashSet::new();

    for (i, row) in lines.iter().enumerate() {
        for (j, val) in row.chars().enumerate() {
            if val == '#' {
                println!("{i},{j}");
                trees.insert((i as i32, j as i32));
            }
        }
    }

    let mut num_trees = 0;
    for t1 in trees.iter() {
        for t2 in trees.iter() {
            // t1 top left, t2 top right
            if t1.0 == t2.0 && t1.1 == t2.1 { continue }
            if !(t1.0 >= t2.0 && t1.1 <= t2.1) { continue }
            // if !(t1.1 <= t2.1) { continue }
            let dx = t2.1 - t1.1;
            let dy = t2.0 - t1.0;
            let t3 = (t1.0 + dx, t1.1 - dy);
            let t4 = (t2.0 + dx, t2.1 - dy);


            println!("{:?} {:?} {dx} {dy} {:?} {:?}",t1, t2, t3, t4);
            if trees.contains(&t3) && trees.contains(&t4) {
                num_trees += 1;
                println!("{:?} {:?} {:?} {:?}", t1, t2, t3, t4);


            let mut tree_list = [t1, t2, &t3, &t4];
            tree_list.sort();
            squares.insert((
                **(tree_list.get(0)).unwrap(),
                **(tree_list.get(1)).unwrap(),
                **(tree_list.get(2)).unwrap(),
                **(tree_list.get(3)).unwrap()
        ));

            }


        }
    }
    println!("num_trees:{num_trees}");
    let let_squares = squares.len();
    println!("squares:{let_squares}");
}
