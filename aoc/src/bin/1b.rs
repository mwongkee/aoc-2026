use std::fs;
use std::collections::HashMap;

fn main() {
    let content = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/1b.txt")
    .expect("Need contents");

    let lines = content.lines();

    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in lines {
        let num = line.trim().parse::<i32>().unwrap();
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }

    let mut elems: Vec<_> = counts.iter().collect();
    elems.sort_by(|a, b|
    a.1.cmp(b.1));

    println!("Elems:{:?}", elems);

    let mut prod = 1;
    for elem in &elems[0..3] {
        prod *= elem.0;
    }
    println!("Answer:{:?}", prod);
}