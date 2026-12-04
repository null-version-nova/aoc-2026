use crate::read_from_file;

fn verify(instruction: &str, code: &str) -> bool {
    let mut iv: Vec<char> = Vec::from_iter(instruction.chars());
    let mut it = (0..iv.len()).cycle();
    for i in code.chars() {
        let idx = it.next().expect("Invalid instruction");
        if i != iv[idx] && i != '?' {
            if iv[idx] == '?' {
                iv[idx] = i;
            } else {
                return false;
            }
        }
    }
    true
}

fn resolve(input: &str) -> usize {
    let mut instruction = String::new();
    for i in input.chars() {
        instruction.push(i);
        if verify(&instruction, input) {
            println!("Confirming instruction {} for code {}", instruction, input);
            return instruction.len();
        }
    }
    panic!("Unable to resolve {}.", input)
}

pub fn part1() {
    let file = read_from_file("./input/day4.txt");
    let mut cost = 0;
    for barcode in file.lines() {
        cost += resolve(barcode);
    }
    println!("The total cost is {}.", cost);
}
pub fn part2() {
    let file = read_from_file("./input/day4.txt").replace('\n', "");
    let cost = resolve(file.as_str());
    println!("The total cost is {}.", cost);
}
