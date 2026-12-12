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

    let mut acc_set: BTreeSet<(i64, i64)> = BTreeSet::new();
    acc_set.insert((3, 3));

        println!("hi");
    for line in lines {
        println!("hi");
        println!("line->{line}");
        println!("acc_set:{:?}", acc_set);
        let mut acc_set_new: BTreeSet<(i64, i64)> = BTreeSet::new();
        if let Some(mtch) = add_re.captures(&line) {
            println!("add");

            let f1 = mtch.get(1).unwrap().as_str().parse::<i64>().unwrap();
            let f2 = mtch.get(2).unwrap().as_str();
            if f2.len() == 0 {

                for acc in &acc_set {
                    let v1 = acc.0 - f1;
                    let v2 = acc.1 - f1;
                    acc_set_new.insert((v1, v2));
                }
            } else if let Some(cond) = cond_re.captures(&f2) {
            let c1 = cond.get(1).unwrap().as_str();
            let c2 = cond.get(2).unwrap().as_str().parse::<i64>().unwrap();
            println!("cond {:?} {:?}", c1, c2);

            if c1 == ">" {
                println!("add c11");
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
                    println!("add c12");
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
                    println!("add c13");
                    for acc in &acc_set {
                        acc_set_new.insert((acc.0 - f1, acc.1 - f1));
                    }
                }
            }

            println!("add acc_set_new {:?}", acc_set_new);
        } else if let Some(mtch) = sub_re.captures(&line) {
            let f1 = mtch.get(1).unwrap().as_str().parse::<i64>().unwrap();
            let f2 = mtch.get(2).unwrap().as_str();
            if f2.len() == 0 {
                for acc in &acc_set {
                    let v1 = f1 - acc.0;
                    let v2 = f1 - acc.1;
                    acc_set_new.insert((v2, v1));
                }
            } else if let Some(cond) = cond_re.captures(&f2) {
                let c1 = cond.get(1).unwrap().as_str();
                let c2 = cond.get(2).unwrap().as_str().parse::<i64>().unwrap();
                // println!("cond {:?} {:?}", c1, c2);

                if c1 == ">" {
                    for acc in &acc_set {
                        let v1 = f1 - acc.0; // high
                        let v2 = f1 - acc.1; // low
                        if v1 > c2 {
                            acc_set_new.insert((max(c2 + 1, v2), v1));
                        }
                        if c2 >= acc.1 {
                            acc_set_new.insert((acc.0, min(c2, acc.1)));
                        }
                    }
                } else if c1 == "<" {
                    for acc in &acc_set {
                        let v1 = f1 - acc.0;
                        let v2 = f1 - acc.1;
                        println!("v1:{v1} v2:{v2} c2:{c2} acc0:{:?} acc1:{:?}", acc.0, acc.1);
                        if v1 < c2 {
                            println!("case1");
                            acc_set_new.insert((v2, min(c2 - 1, v1)));
                        }
                        if c2 <= acc.0 {
                            println!("case2");
                            acc_set_new.insert((max(c2, acc.0), acc.1));
                        }
                    }
                } else {
                    for acc in &acc_set {
                        acc_set_new.insert((f1 - acc.1, f1 - acc.0));
                    }
                }
            }

            println!("acc_set_new {:?}", acc_set_new);
        }

        let mut collapsed: BTreeSet<(i64, i64)> = BTreeSet::new();
        let mut buffer: BTreeSet<i64> = BTreeSet::new();
        for acc in acc_set_new.iter() {
            if buffer.len() == 0 || (buffer.last().unwrap() + 1) >= acc.0 {
                buffer.insert(acc.1);
            } else {
                collapsed.insert((*buffer.first().unwrap(), *buffer.last().unwrap()));
                buffer.clear();
                buffer.insert(acc.0);
                buffer.insert(acc.1);
            }
        }
        collapsed.insert((*buffer.first().unwrap(), *buffer.last().unwrap()));
        acc_set = collapsed;

    }

}
