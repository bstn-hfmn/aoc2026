use std::collections::HashSet;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d03").expect("Failed to read input");
    let forest = Forest::from(data.lines());

    println!("Squares (Aligned): {}", count_squares(&forest.trees, false));
    println!("Squares (Rotated): {}", count_squares(&forest.trees, true));
}

fn count_squares(trees: &[Point], rotated: bool) -> usize {
    let set: HashSet<(isize, isize)> = trees
        .iter()
        .map(|p| (p.row as isize, p.column as isize))
        .collect();

    let mut found = 0;
    for a in trees {
        for b in trees {
            if a == b {
                continue;
            }

            let (ar, ac) = (a.row as isize, a.column as isize);
            let (br, bc) = (b.row as isize, b.column as isize);

            let (dr, dc) = (br - ar, bc - ac); // 0, 4

            if !rotated && (dr != 0 && dc != 0) {
                continue;
            }

            let (rr, rc) = (-dc, dr);
            let c = (br + rr, bc + rc);
            let d = (ar + rr, ac + rc);

            if set.contains(&c) && set.contains(&d) {
                found += 1;
            }
        }
    }

    found / 4
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
struct Point {
    row: usize,
    column: usize,
}

#[derive(Debug)]
struct Forest {
    trees: Vec<Point>,
}

impl<'a> From<std::str::Lines<'a>> for Forest {
    fn from(lines: std::str::Lines<'a>) -> Self {
        let lines: Vec<&str> = lines.collect();

        let mut trees: Vec<Point> = Vec::new();
        for (row, line) in lines.iter().enumerate() {
            for (column, character) in line.chars().enumerate() {
                match character {
                    '#' => trees.push(Point { row, column }),
                    '.' => continue,
                    _ => panic!("Encountered unknown character for forest {character}"),
                }
            }
        }

        Forest { trees }
    }
}
