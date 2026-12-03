use crate::read_from_file;

pub fn part1() {
    let file = read_from_file("./input/day3.txt");
    let forest: Vec<Vec<usize>> = {
        let mut out = vec![];
        for i in file.lines() {
            let mut line = vec![];
            for j in i.char_indices() {
                if j.1 == '#' {
                    line.push(j.0);
                }
            }
            out.push(line);
        }
        out
    };
    let mut square_amount = 0;
    let vss = forest.iter().count() - 1;
    for lidx in 0..vss {
        let line_size = forest[lidx].iter().count();
        for start_idx in 0..line_size {
            let start = forest[lidx][start_idx];
            for end_idx in (start_idx + 1)..line_size {
                let end = forest[lidx][end_idx];
                let bottom_line = &forest.get(lidx + (end - start));
                if bottom_line.is_none() {
                    break;
                }
                let bottom_line = bottom_line.unwrap();
                if bottom_line.contains(&start) && bottom_line.contains(&end) {
                    square_amount += 1;
                }
            }
        }
    }
    println!("The amount of squares is {}.", square_amount);
}

pub fn part2() {
    let file = read_from_file("./input/day3.txt");
    let forest: Vec<(usize, usize)> = {
        let mut out = vec![];
        let lines: Vec<_> = file.lines().collect();
        for i in 0..lines.iter().count() {
            for j in lines[i].char_indices() {
                if j.1 == '#' {
                    out.push((j.0, i));
                }
            }
        }
        out
    };
    let mut square_amount = 0;
    let forest_size = forest.iter().count();
    for start_idx in 0..forest_size {
        let tl = forest[start_idx];
        for end_idx in (start_idx + 1)..forest_size {
            let tr = forest[end_idx];
            if tr.0 <= tl.0 {
                continue;
            } else {
                let hdist = tr.0 - tl.0;
                let vdist = tr.1 - tl.1;
                if tl.0 < vdist {
                    continue;
                }
                let bl = (tl.0 - vdist, tl.1 + hdist);
                let br = (tr.0 - vdist, tr.1 + hdist);
                if forest.contains(&bl) && forest.contains(&br) {
                    square_amount += 1;
                }
            }
        }
    }
    println!("The amount of squares is {}.", square_amount);
}
