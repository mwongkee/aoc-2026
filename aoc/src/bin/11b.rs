use regex::Regex;
use std::cmp::max;
use std::cmp::min;
use std::collections::BTreeSet;
use std::{collections::HashSet, fs};

fn main() {
    let content_str =
        fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/11a_test.txt")
            .expect("Need contents");
    let mut lines: Vec<String> = content_str.lines().map(String::from).collect();
    lines.reverse();

    let add_re = Regex::new(r"acc = acc \+ ([+-]?\d*)(.*)").unwrap();
    let sub_re = Regex::new(r"acc = ([+-]?\d*) - acc(.*)").unwrap();
    let cond_re = Regex::new(r" if acc ([<>]) ([+-]?\d*)").unwrap();

    let mut accs: Vec<i64> = Vec::new();
    accs.push(2026);

    let mut acc_set: BTreeSet<(i64, i64)> = BTreeSet::new();
    acc_set.insert((3, 3));

    for line in lines {
        let mut accs_new: Vec<i64> = Vec::new();
        let mut acc_set_new: BTreeSet<(i64, i64)> = BTreeSet::new();
        if let Some(mtch) = add_re.captures(&line) {
            let f1 = mtch.get(1).unwrap().as_str().parse::<i64>().unwrap();
            let f2 = mtch.get(2).unwrap().as_str();
            if f2.len() == 0 {
                continue;
            }
            if let Some(cond) = cond_re.captures(&f2) {
                let c1 = cond.get(1).unwrap().as_str();
                let c2 = cond.get(2).unwrap().as_str().parse::<i64>().unwrap();
                // println!("cond {:?} {:?}", c1, c2);

                if c1 == ">" {
                    for acc in &acc_set {
                        let v1 = acc.0 - f1;
                        let v2 = acc.1 - f1;
                        if v2 > c2 {
                            acc_set_new.insert((max(c2 + 1, v1), v2));
                        }
                        if c2 >= acc.0 {
                            acc_set_new.insert((acc.0, min(c2, acc.1)));
                        }
                    }
                } else if c1 == "<" {
                    for acc in &acc_set {
                        let v1 = acc.0 - f1;
                        let v2 = acc.1 - f1;
                        println!("v1:{v1} v2:{v2} c2:{c2} acc0:{:?} acc1:{:?}", acc.0, acc.1);
                        if v1 < c2 {
                            println!("case1");
                            acc_set_new.insert((v1, min(c2 - 1, v2)));
                        }
                        if c2 <= acc.0 {
                            println!("case2");
                            acc_set_new.insert((max(c2, acc.0), acc.1));
                        }
                    }
                } else {
                    for acc in &acc_set {
                        acc_set_new.insert((acc.0 - f1, acc.1 - f1));
                    }
                }
            }

            println!("acc_set_new {:?}", acc_set_new);
        }

        let unique: HashSet<i64> = accs_new.into_iter().collect();
        accs = unique.into_iter().collect();

        println!("{:?} {:?}", accs.len(), line);
    }

    println!("final: {:?}", accs);

    let unique: HashSet<i64> = accs.into_iter().collect();
    println!("num: {:?}", unique.len());
}
