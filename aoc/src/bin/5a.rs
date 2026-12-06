use std::fs;
// use std::collections::HashMap;
use regex::Regex;
fn main() {

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/5a_test.txt")
    .expect("Need contents");
    println!("{content_str}");

    struct Calc<F: Fn(i32) -> i32>(Vec<F>);
    let mut funcs = Calc(Vec::new());

    let reg = Regex::new(r"\[(.*?)]").unwrap();
    let arrow_reg = Regex::new(r"\[(\d)->(\d)]").unwrap();
    let div_reg = Regex::new(r"\[/(\d)]").unwrap();
    let mult_reg = Regex::new(r"\[\*(\d)]").unwrap();
    let digit_reg = Regex::new(r"\[(\d)]").unwrap();

    for mat in reg.find_iter(&content_str) {
        println!("{:?}", mat);

        if mat.as_str() == "[oct]" {
            println!("[oct]");
        } else if mat.as_str() == "[bksp]" {
            println!("[bksp]");
        }
        else if let Some(x) =  arrow_reg.captures(mat.as_str()) {
            println!("arrow:{:?}, {:?}", x.get(1), x.get(2));
        }
        else if let Some(x) =  div_reg.captures(mat.as_str()) {
            println!("div:{:?}", x.get(1));
        }
        else if let Some(x) =  mult_reg.captures(mat.as_str()) {
            println!("mult:{:?}", x.get(1));
        }
        else if let Some(x) =  digit_reg.captures(mat.as_str()) {
            println!("digit:{:?}", x.get(1));
            let digit: i32 = x.get(1).unwrap().as_str().parse::<i32>().unwrap();
            funcs.0.push(|x| x*10 + digit);

        }
    }


    // let cap = reg.captures(&content_str).unwrap();
    // for c in cap.iter() {
    //     println!("{:?}", c.unwrap());
    // }
    // println!("{:?}", cap);

    // let lines: Vec<String> = content_str.lines().map(String::from).collect();

    // let barcode = lines.join("");
    // println!("{barcode}");
    // println!("{:?}", barcode.len());

    // let score = solve_line(&barcode);
    // println!("{barcode} {score}");

}
