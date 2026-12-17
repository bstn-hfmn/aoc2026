use ::std::collections::HashMap;

type Interval = (i128, i128);
fn merge(intervals: &mut Vec<Interval>) -> Vec<Interval> {
    intervals.sort();

    let mut result: Vec<Interval> = Vec::new();
    for (low, high) in intervals {
        if let Some((_, lh)) = result.last_mut()
            && *low <= *lh + 1
        {
            *lh = (*lh).max(*high);
        } else {
            result.push((*low, *high));
        }
    }

    result
}

fn split(r: Interval, cut: i128) -> (Option<Interval>, Option<Interval>) {
    let below = (r.0, r.1.min(cut - 1));
    let above = (r.0.max(cut), r.1);
    let valid = |i: Interval| (i.0 <= i.1).then_some(i);

    (valid(below), valid(above))
}

fn partition(r: Interval, condition: &Condition) -> (Option<Interval>, Option<Interval>) {
    match condition {
        Condition::Greater(_, num) | Condition::Less(_, num) => {
            let Variable::Number(num) = num else {
                unreachable!("Malformed condition");
            };

            match condition {
                Condition::Less(..) => split(r, *num),
                Condition::Greater(..) => {
                    let (lower, upper) = split(r, *num + 1);
                    (upper, lower)
                }
            }
        }
    }
}

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d11").expect("Failed to read input");

    let mut enviroment = Enviroment::default();
    enviroment.set("acc", 2026);
    for line in data.lines() {
        let expr = Expression::from(line);
        expr.evaluate(&mut enviroment);
    }

    println!("Part 1: {}", enviroment.get("acc"));

    let mut intervals: Vec<Interval> = Vec::from([(2026, 2026)]);
    for line in data.lines().rev() {
        let Expression::Assignment(_, expression) = Expression::from(line) else {
            unreachable!("Line was not an assignment expression");
        };

        let mut evaluated: Vec<Interval> = Vec::new();
        for &interval in &intervals {
            match expression.as_ref() {
                Expression::Minus(.., condition) | Expression::Plus(.., condition) => {
                    let (low, high) = interval;
                    let (il, ih) = match expression.as_ref() {
                        Expression::Minus(lhs, ..) => {
                            let Variable::Number(lhs) = lhs else {
                                unreachable!("Expected 'lhs' to a be number");
                            };

                            (lhs - high, lhs - low)
                        }
                        Expression::Plus(.., rhs, _) => {
                            let Variable::Number(rhs) = rhs else {
                                unreachable!("Expected 'rhs' to a be number");
                            };

                            (low - rhs, high - rhs)
                        }
                        _ => unreachable!(),
                    };

                    if let Some(condition) = condition {
                        let (passed, _) = partition((il, ih), condition);
                        let (_, skipped) = partition((low, high), condition);

                        evaluated.extend(passed);
                        evaluated.extend(skipped);
                    } else {
                        evaluated.push((il, ih));
                    }
                }

                _ => unreachable!(),
            }
        }

        intervals = merge(&mut evaluated);
    }

    let total: i128 = intervals.iter().map(|&(low, high)| high - low + 1).sum();
    println!("Part 2: {total}");
}

#[derive(Debug, Clone)]
enum Condition {
    Greater(Variable, Variable),
    Less(Variable, Variable),
}

impl Condition {
    fn parse(value: &[&str]) -> Option<Condition> {
        let mut iter = value.iter().copied();
        let variable = iter.next()?;
        let variable = Variable::from(variable);

        match iter.next() {
            Some(op) => match op {
                ">" => Some(Condition::Greater(variable, Variable::from(iter.next()?))),
                "<" => Some(Condition::Less(variable, Variable::from(iter.next()?))),
                _ => None,
            },

            None => None,
        }
    }
}

impl Evaluatable<bool> for Condition {
    fn evaluate(&self, enviroment: &mut Enviroment) -> bool {
        match self {
            Condition::Less(a, b) => {
                let a: i128 = enviroment.resolve(a);
                let b: i128 = enviroment.resolve(b);

                a < b
            }
            Condition::Greater(a, b) => {
                let a: i128 = enviroment.resolve(a);
                let b: i128 = enviroment.resolve(b);

                a > b
            }
        }
    }
}

#[derive(Debug, Clone)]
enum Variable {
    Identifier(String),
    Number(i128),
}

impl From<&str> for Variable {
    fn from(value: &str) -> Self {
        if let Ok(digit) = value.parse::<i128>() {
            Variable::Number(digit)
        } else {
            Variable::Identifier(value.to_string())
        }
    }
}

#[derive(Debug, Default)]
struct Enviroment {
    variables: HashMap<String, i128>,
}

impl Enviroment {
    fn get(&self, variable: &str) -> i128 {
        *self.variables.get(variable).unwrap()
    }

    fn set(&mut self, variable: &str, value: i128) {
        self.variables.insert(variable.to_string(), value);
    }

    fn resolve(&self, variable: &Variable) -> i128 {
        match variable {
            Variable::Identifier(ident) => self.get(ident),
            Variable::Number(num) => *num,
        }
    }
}

trait Evaluatable<T> {
    fn evaluate(&self, enviroment: &mut Enviroment) -> T;
}

#[derive(Debug, Clone)]
enum Expression {
    Assignment(Variable, Box<Expression>),
    Plus(Variable, Variable, Option<Condition>),
    Minus(Variable, Variable, Option<Condition>),
}

impl Evaluatable<i128> for Expression {
    fn evaluate(&self, enviroment: &mut Enviroment) -> i128 {
        match self {
            Self::Assignment(variable, expr) => {
                let evaluated = expr.evaluate(enviroment);
                match variable {
                    Variable::Identifier(ident) => enviroment.set(ident, evaluated),
                    Variable::Number(_) => unreachable!(),
                };

                evaluated
            }
            Self::Plus(lhs, rhs, condition) | Self::Minus(lhs, rhs, condition) => {
                let lhs: i128 = enviroment.resolve(lhs);
                let rhs: i128 = enviroment.resolve(rhs);

                let conditional = condition
                    .as_ref()
                    .is_none_or(|condition| condition.evaluate(enviroment));

                if conditional {
                    match self {
                        Self::Plus(..) => lhs + rhs,
                        Self::Minus(..) => lhs - rhs,
                        _ => unreachable!(),
                    }
                } else {
                    match self {
                        Self::Plus(..) => lhs,
                        Self::Minus(..) => rhs,
                        _ => unreachable!(),
                    }
                }
            }
        }
    }
}

impl From<&str> for Expression {
    fn from(value: &str) -> Self {
        if let Some((variable, expr)) = value.split_once('=') {
            return Expression::Assignment(
                Variable::from(variable.trim()),
                Box::new(Expression::from(expr.trim())),
            );
        }

        let mut parts = value.split_ascii_whitespace();

        let lhs = Variable::from(parts.next().unwrap().trim());
        match lhs {
            Variable::Identifier(..) | Variable::Number(..) => {
                let op = parts.next().unwrap().trim();
                let rhs = Variable::from(parts.next().unwrap().trim());

                let mut condition: Option<Condition> = None;
                if parts.next().is_some() {
                    let remaining = parts.collect::<Vec<&str>>();
                    condition = Condition::parse(&remaining);
                }

                match lhs {
                    Variable::Identifier(ident) => {
                        assert_eq!(op, "+");
                        Expression::Plus(Variable::Identifier(ident), rhs, condition)
                    }
                    Variable::Number(num) => {
                        assert_eq!(op, "-");
                        Expression::Minus(Variable::Number(num), rhs, condition)
                    }
                }
            }
        }
    }
}
