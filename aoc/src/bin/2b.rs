use std::fs;
use std::collections::HashMap;

fn main() {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut transitions: HashMap<String, i32> = HashMap::new();
    let mut counts: HashMap<&char, i32> = HashMap::new();
    for (i1, w1) in waypoints.iter().enumerate() {
        for (i2, w2) in waypoints.iter().enumerate() {
            let dist: i32 = (if i2 <= i1 {6 + i2 - i1} else {i2 - i1}) as i32; 
            transitions.insert(format!("{w1}{w2}"), dist);
        }

    }


    println!("{:?}", transitions);

    let content_str = fs::read_to_string("/home/mattw/local_wsl_github_code/aoc-2026/aoc/inputs/2b.txt")
    .expect("Need contents");
    let mut content: Vec<char> = content_str.chars().collect();
    content.insert(0, 'r');

    let mut total_distance = 0;

    println!("{content_str}");
    

    for i in content.iter() {
        let count = counts.entry(&i).or_insert(0);
        *count += 1;
    }
    println!("counts:{:?}", counts);

    let mut optimized: Vec<char> = Vec::new();
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if counts.contains_key(&c) {
        let times = counts.get(&c).expect("times");
        for i in 0..*times {
             optimized.push(c);
        }
    }
    }


    for i in 0..content_str.len() {
        let k1 = optimized.get(i).expect("expected char");
        let k2 = optimized.get(i+1).expect("expected char");
        let k =  format!("{k1}{k2}");

        println!("{:?}", k);

        let step_distance = transitions.get(&k).expect("expected distance");
        println!("{k} {step_distance}");
        total_distance += step_distance;
    }

    println!("total_distance: {:?}", total_distance);
    
    // let lines = content.lines();

    // let mut counts: HashMap<i32, i32> = HashMap::new();
    // for line in lines {
    //     let num = line.trim().parse::<i32>().unwrap();
    //     let count = counts.entry(num).or_insert(0);
    //     *count += 1;
    // }

    // let mut elems: Vec<_> = counts.iter().collect();
    // elems.sort_by(|a, b|
    // b.1.cmp(a.1));

    // println!("Elems:{:?}", elems);

    // let mut prod = 1;
    // for elem in &elems[0..3] {
    //     prod *= elem.0;
    // }
    // println!("Answer:{:?}", prod);
}
