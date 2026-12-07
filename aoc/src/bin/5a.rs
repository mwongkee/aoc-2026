use std::fs;
// use std::collections::HashMap;
use std::collections::HashSet;
use std::hash::Hash;
use regex::Regex;

fn main() {

    // let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/5a_test.txt")
    // .expect("Need contents");
    // println!("{content_str}");

    let mut nums: HashSet<i32> = HashSet::new();
    for i in 0..10 {
        for j in 0..10 {
            for k in 0..10 {
                nums.insert(apply_fn(k, apply_fn(j, apply_fn(i, 0))));

            }
        }
    }

    let mut total = 0;
    for num in nums.iter() {
        total += num;
        println!("{num}");
    }
    println!("total:{total}");


    // for i in 0..10 {
    //     let test = apply_fn(i, 1501);
    //     println!("{i} = {test}");
    // }
}

fn apply_fn(i: i32, x: i32) -> i32 {
    if i == 0 {
        return x;
    } else if i == 1 {
        let xc = x.to_string().replace('0', &String::from('9'));
        return xc.parse::<i32>().unwrap();
    } else if i == 2 {
        let mut xc = x.to_string();
        // println!("{xc}");
        xc.pop();
        if xc.len() == 0 { return 0; }
        // println!("{xc}");
        return xc.parse::<i32>().unwrap();
    } else if i == 3  {
        let xc = x.to_string().replace('1', &String::from('9'));
        return xc.parse::<i32>().unwrap();
    } else if i == 4  {
        return x / 2;
    } else if i == 5  {
        let xc = format!("{x:o}");
        return xc.parse::<i32>().unwrap();
    } else if i == 6   {
        return x*10 + 3;
    } else if i == 7   {
        return x*10 + 2;
    } else if i == 8   {
        return x*9;
    } else if i == 9   {
        return x*5;
    } else { return 0; }
}
