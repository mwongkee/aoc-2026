use std::fs;
use std::collections::HashMap;
fn main() {

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/4b.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();

    let barcode = lines.join("");
    println!("{barcode}");
    println!("{:?}", barcode.len());

    let score = solve_line(&barcode);
    println!("{barcode} {score}");

}

fn get_score(stem: &String, line: &String) -> i32 {
    let stem_len = stem.len();
    for (i, c) in line.chars().enumerate() {
        let stem_i = i % stem_len;
        // println!("{stem_i} {i} {stem}");
        if c == '?' || c == stem.chars().nth(stem_i).unwrap() {
            if (i == line.len() - 1) {
                return i as i32 + 1;
            } 
            continue 
        } else {
            return i as i32;
        }
    }

    return 0;
}

fn solve_line(line: &String) -> i32 {
    for i in 1..line.len() {
        let res = test_stem_len(line, i);
        println!("{i} {res}");
        if res { break};
    }
    return 0;
}


fn test_stem_len(line: &String, stem_len: usize) -> bool {
    let mut chars: HashMap<usize, char> = HashMap::new();
    for (j, c) in line.chars().enumerate() {
        let index = j % stem_len;
        if c == '?' { continue }

        match chars.get(&index) {
            Some(x) => {
                if x != &c {
                    return false;
                }
            },
            None => {
                chars.insert(index, c);
            }
        }
    }
    return true;
}