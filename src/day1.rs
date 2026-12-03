use std::collections::HashMap;

use crate::read_from_file;

pub fn part1() {
    let file = read_from_file("./input/day1.txt");
    let lines = file
        .lines()
        .map(|line| i32::from_str_radix(line, 10).expect("input is bad"));
    let freq: HashMap<i32, usize> = {
        let mut out: HashMap<i32, usize> = HashMap::new();
        for i in lines {
            if out.contains_key(&i) {
                *out.get_mut(&i).unwrap() += 1;
            } else {
                out.insert(i, 1);
            }
        }
        out
    };
    let mut freq = {
        let mut out = vec![];
        for i in freq.iter() {
            out.push((*i.0, *i.1));
        }
        out
    };
    freq.sort_by(|a, b| b.1.cmp(&a.1));
    let answer = freq[0].0 * freq[1].0 * freq[2].0;
    println!("Answer is {}.", answer);
}

pub fn part2() {
    let file = read_from_file("./input/day1.txt");
    let lines = file
        .lines()
        .map(|line| i32::from_str_radix(line, 10).expect("input is bad"));
    let freq: HashMap<i32, usize> = {
        let mut out: HashMap<i32, usize> = HashMap::new();
        for i in lines {
            if out.contains_key(&i) {
                *out.get_mut(&i).unwrap() += 1;
            } else {
                out.insert(i, 1);
            }
        }
        out
    };
    let mut freq = {
        let mut out = vec![];
        for i in freq.iter() {
            out.push((*i.0, *i.1));
        }
        out
    };
    freq.sort_by(|a, b| {
        a.1.cmp(&b.1) // literally the only change for part 2. i am so awesome.
    });
    let answer = freq[0].0 * freq[1].0 * freq[2].0;
    println!("Answer is {}.", answer);
}
