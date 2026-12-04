use std::fs;
use std::collections::HashMap;
fn main() {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/4a_test.txt")
    .expect("Need contents");
    let lines: Vec<String> = content_str.lines().map(String::from).collect();

    for line in lines {
        println!("{:?}", line);

        let mut candidate_stems :HashMap<String, i32> = HashMap::new();

        for color in colors {
            let new_stem = String::from(color);
            let score = get_score(&new_stem, &line);
            // println!("{line}: {new_stem}, {score}");
            if score > 0 {
                candidate_stems.insert(new_stem, score);
            }
        }
        for level in 1..line.len() {
            println!("level:{level}");


            let mut next_candidate_stems :HashMap<String, i32> = HashMap::new();

            for (candidate_stem, old_score) in candidate_stems {
                println!("candidate_stem:{candidate_stem}");
                for color in colors {
                    let mut new_stem = String::from(&candidate_stem);
                    new_stem.push(color);
                    let score = get_score(&new_stem, &line);
                    println!("{new_stem} {old_score} -> {score}");
                    if score > old_score {
                        println!("{new_stem} {old_score} -> {score}");
                        if score == line.len() as i32 {
                            println!("Found:{line} {new_stem} {:?}", new_stem.len());
                        }
                        next_candidate_stems.insert(new_stem, score);
                        println!("now:{:?}", next_candidate_stems.len());

                    }
                }
            }
            candidate_stems = next_candidate_stems;
            println!("Remaining:{:?}", candidate_stems.len());
        }
        println!("{:?}", candidate_stems);

        
    }

}

fn get_score(stem: &String, line: &String) -> i32 {
    let stem_len = stem.len();
    for (i, c) in line.chars().enumerate() {
        let stem_i = i % stem_len;
        // println!("{stem_i} {i} {stem}");
        if stem == "rgb" {
            println!("{stem}, {line}, {stem_i}, {i}, {c}");
        }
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