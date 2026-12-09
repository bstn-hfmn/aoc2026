use ::std::collections::HashMap;
type Symbol = String;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d07").expect("Failed to read input");

    let equations = Equations::from(data.lines());
    println!("Part 1: {:?}", equations.solve("SHOVEL"));
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl<'a> From<(&'a str, &'a str)> for Point {
    fn from(value: (&'a str, &'a str)) -> Self {
        Point {
            x: value
                .0
                .parse()
                .unwrap_or_else(|_| panic!("Failed to parse point (x: {})", value.0)),

            y: value
                .1
                .parse()
                .unwrap_or_else(|_| panic!("Failed to parse point (y: {})", value.1)),
        }
    }
}

#[derive(Debug)]
#[allow(dead_code)]
enum Statement {
    Absolute(Point),
    Relative(Symbol, Point),
    Between(Symbol, Symbol),
}

#[derive(Debug)]
struct Equations {
    equations: HashMap<Symbol, Vec<Statement>>,
}

impl Equations {
    fn solve(&self, symbol: &str) -> Option<Point> {
        if let Some(stmts) = self.equations.get(symbol) {
            match stmts.first().unwrap() {
                Statement::Absolute(p) => Some(*p),
                Statement::Between(a, b) => {
                    let p0: Point = self.solve(a)?;
                    let p1: Point = self.solve(b)?;

                    Some(Point {
                        x: p0.x + ((p1.x - p0.x) / 2),
                        y: p0.y + ((p1.y - p0.y) / 2),
                    })
                }
                Statement::Relative(s, p) => {
                    let p0: Point = self.solve(s)?;

                    Some(Point {
                        x: p.x + p0.x,
                        y: p.y + p0.y,
                    })
                }
            }
        } else {
            None
        }
    }
}

impl<'a> From<std::str::Lines<'a>> for Equations {
    fn from(value: std::str::Lines<'a>) -> Self {
        let mut equations: HashMap<Symbol, Vec<Statement>> = HashMap::new();
        for line in value {
            let mut parts = line.split(" ");

            let symbol: &str = parts.next().unwrap();
            assert_eq!("is", parts.next().unwrap());
            let op = parts.next().expect("Invalid statement");

            let entry = equations.entry(String::from(symbol)).or_default();
            if op == "at" {
                let point: Point = parts
                    .next()
                    .unwrap()
                    .split_once(",")
                    .map(Point::from)
                    .expect("Failed to get point");

                entry.push(Statement::Absolute(point));
            } else if op == "between" {
                let a: Symbol = String::from(parts.next().unwrap());
                assert_eq!("and", parts.next().unwrap());
                let b: Symbol = String::from(parts.next().unwrap());

                entry.push(Statement::Between(a, b));
            } else if op.starts_with("+") || op.starts_with("-") {
                let point: Point = op
                    .split_once(",")
                    .map(Point::from)
                    .expect("Failed to get point");

                assert_eq!("from", parts.next().unwrap());
                let s: Symbol = String::from(parts.next().unwrap());

                entry.push(Statement::Relative(s, point));
            } else {
                unreachable!("Unknown operation for equation");
            }
        }

        Equations { equations }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_equation_solve() {
        let data =
            std::fs::read_to_string("../input/aoc2026_d07_test").expect("Failed to read input");

        let equations = Equations::from(data.lines());
        assert_eq!(Some(Point::from(("10606", "13707"))), equations.solve("A"));
        assert_eq!(Some(Point::from(("10623", "13546"))), equations.solve("B"));
        assert_eq!(Some(Point::from(("10410", "13777"))), equations.solve("C"));
        assert_eq!(Some(Point::from(("10501", "13717"))), equations.solve("D"));
        assert_eq!(Some(Point::from(("10379", "13888"))), equations.solve("E"));
        assert_eq!(
            Some(Point::from(("10185", "13797"))),
            equations.solve("SHOVEL")
        );
    }
}
