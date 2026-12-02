use crate::read_from_file;

pub fn part1() {
    let file = read_from_file("./input/day2.txt");
    let mut idx = 0;
    let mut dist = 0;
    for i in file.chars().map(|c| {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("invalid input")
        }
    }) {
        let mut curr_dist: i32 = i - idx;
        curr_dist = curr_dist.rem_euclid(6);
        if curr_dist == 0 {
            curr_dist = 6;
        }
        dist += curr_dist;
        idx = i;
    }
    println!("Total distance is {}.",dist);
}

pub fn part2() {
    let file = read_from_file("./input/day2.txt");
    let mut dist = 0;
    let mut count = [0,0,0,0,0,0];
    for i in file.chars().map(|c| {
        match c {
            'r' => 0,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            _ => panic!("invalid input")
        }
    }) {
        count[i] += 1;
    }
    let mut idx = 0;
    println!("{:?}",count);
    for i in 0..6 {
        if count[i as usize] == 0 {
            println!("Ccurrent distance is {}.",dist);
            continue
        }
        if idx != i {
            let curr_dist: i32 = i - idx;
            dist += 6 - curr_dist.rem_euclid(6);
            count[i as usize] -= 1;
            idx = i;
        }
        if count[i as usize] == 0 {
            println!("Ccurrent distance is {}.",dist);
            continue
        }
        dist += count[i as usize] * 6;
        println!("Ccurrent distance is {}.",dist);
    }
    println!("Total distance is {}.",dist);
}