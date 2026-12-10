use ::std::{collections::HashMap, fmt::Display};
type Symbol = String;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d07").expect("Failed to read input");
    let assignments = Instructions::from(data.lines());

    let mut solver = Solver::default();
    let mut augments: Vec<Point> = Vec::new();

    for (symbol, instructions) in &assignments {
        for instruction in instructions {
            match instruction {
                Instruction::Absolute(pt) => {
                    augments.push(*pt);
                    solver.append(&[(symbol, 1.0)]);
                }
                Instruction::Relative(from, pt) => {
                    augments.push(*pt);
                    solver.append(&[(from, -1.0), (symbol, 1.0)]);
                }
                Instruction::Between(a, b) => {
                    augments.push(Point::from((0, 0)));
                    solver.append(&[(a, -1.0), (b, -1.0), (symbol, 2.0)]);
                }
            }
        }
    }

    println!("Part 1: {:?}", solver.solve(&augments, "SHOVEL"));
    println!("Part 2: {:?}", solver.solve(&augments, "X"));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl<'a> From<(&'a str, &'a str)> for Point {
    fn from(value: (&'a str, &'a str)) -> Self {
        let (x, y) = value;
        Point {
            x: x.parse()
                .unwrap_or_else(|_| panic!("Failed to parse point (x: {})", value.0)),

            y: y.parse()
                .unwrap_or_else(|_| panic!("Failed to parse point (y: {})", value.1)),
        }
    }
}

impl From<(i64, i64)> for Point {
    fn from(value: (i64, i64)) -> Self {
        Point {
            x: value.0,
            y: value.1,
        }
    }
}

#[derive(Debug)]
enum Instruction {
    Absolute(Point),
    Relative(Symbol, Point),
    Between(Symbol, Symbol),
}

struct Instructions {
    instructions: HashMap<Symbol, Vec<Instruction>>,
}

impl IntoIterator for Instructions {
    type Item = (Symbol, Vec<Instruction>);
    type IntoIter = std::collections::hash_map::IntoIter<Symbol, Vec<Instruction>>;

    fn into_iter(self) -> Self::IntoIter {
        self.instructions.into_iter()
    }
}

impl<'a> IntoIterator for &'a Instructions {
    type Item = (&'a Symbol, &'a Vec<Instruction>);
    type IntoIter = std::collections::hash_map::Iter<'a, Symbol, Vec<Instruction>>;

    fn into_iter(self) -> Self::IntoIter {
        self.instructions.iter()
    }
}

impl<'a> From<std::str::Lines<'a>> for Instructions {
    fn from(value: std::str::Lines<'a>) -> Self {
        let mut instructions: HashMap<Symbol, Vec<Instruction>> = HashMap::new();
        for line in value {
            let mut parts = line.split(" ");

            let symbol: &str = parts.next().unwrap();
            assert_eq!("is", parts.next().unwrap());
            let op = parts.next().expect("Invalid statement");

            let entry = instructions.entry(String::from(symbol)).or_default();
            if op == "at" {
                let point: Point = parts
                    .next()
                    .unwrap()
                    .split_once(",")
                    .map(Point::from)
                    .expect("Failed to get point");

                entry.push(Instruction::Absolute(point));
            } else if op == "between" {
                let a: Symbol = String::from(parts.next().unwrap());
                assert_eq!("and", parts.next().unwrap());
                let b: Symbol = String::from(parts.next().unwrap());

                entry.push(Instruction::Between(a, b));
            } else if op.starts_with("+") || op.starts_with("-") {
                let point: Point = op
                    .split_once(",")
                    .map(Point::from)
                    .expect("Failed to get point");

                assert_eq!("from", parts.next().unwrap());
                let s: Symbol = String::from(parts.next().unwrap());

                entry.push(Instruction::Relative(s, point));
            } else {
                unreachable!("Unknown operation for equation");
            }
        }

        Instructions { instructions }
    }
}

#[derive(Debug, Default)]
struct Solver<'a> {
    matrix: Vec<Vec<f64>>,
    symbols: HashMap<&'a str, usize>,
    rows: Vec<Vec<(&'a str, f64)>>,
}

impl<'a> Solver<'a> {
    fn append(&mut self, coefficents: &[(&'a str, f64)]) {
        self.rows.push(Vec::from(coefficents));

        for (symbol, _) in coefficents {
            if !self.symbols.contains_key(*symbol) {
                let length = self.symbols.len();
                self.symbols.insert(*symbol, length);
            }
        }
    }

    fn solve(&mut self, augments: &[Point], symbol: &'a str) -> Option<Point> {
        assert_eq!(self.rows.len(), augments.len(),);
        self.matrix.clear();

        for rr in &self.rows {
            let row = self.matrix.len();
            self.matrix.push(vec![0.0; self.symbols.len()]);

            for (symbol, coefficent) in rr {
                let col = *self.symbols.get(*symbol).unwrap();
                self.matrix[row][col] = *coefficent;
            }
        }

        for (row, point) in augments.iter().enumerate() {
            self.matrix[row].push(point.x as f64);
            self.matrix[row].push(point.y as f64);
        }

        let num_rows: usize = self.matrix.len();
        let num_columns: usize = self.symbols.len();

        let mut current_row: usize = 0;
        for current_col in 0..num_columns {
            if current_row >= num_rows {
                break;
            }

            let (pivot, max) = self.matrix[current_row..num_rows]
                .iter()
                .enumerate()
                .map(|(index, row)| (current_row + index, row[current_col].abs()))
                .max_by(|(_, a), (_, b)| a.total_cmp(b))
                .unwrap();

            if max < f64::EPSILON {
                continue;
            }

            self.matrix.swap(current_row, pivot);

            let pivot: f64 = self.matrix[current_row][current_col];
            for value in &mut self.matrix[current_row] {
                *value /= pivot;
            }

            for rr in 0..num_rows {
                if rr == current_row || self.matrix[rr][current_col].abs() < f64::EPSILON {
                    continue;
                }

                let factor = self.matrix[rr][current_col];
                for cc in 0..self.matrix[rr].len() {
                    self.matrix[rr][cc] -= factor * self.matrix[current_row][cc];
                }
            }

            current_row += 1;
        }

        let target: usize = *self.symbols.get(symbol).expect("No such symbol");
        for row in &self.matrix {
            let isolated = (0..num_columns).all(|c| c == target || row[c].abs() < f64::EPSILON);
            if row[target].abs() > f64::EPSILON && isolated {
                let x = (row[num_columns] / row[target]).round() as i64;
                let y = (row[num_columns + 1] / row[target]).round() as i64;

                return Some(Point::from((x, y)));
            }
        }

        None
    }
}

impl<'a> Display for Solver<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.matrix.is_empty() {
            return writeln!(f, "[empty]");
        }

        writeln!(f, "[")?;
        for row in &self.matrix {
            write!(f, "{:>4}", "[")?;
            for col in row {
                write!(f, "{col:^8}")?;
            }

            writeln!(f, "]")?;
        }

        writeln!(f, "]")
    }
}
