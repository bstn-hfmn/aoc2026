use ::std::collections::HashMap;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d11").expect("Failed to read input");

    let mut enviroment = Enviroment::default();
    enviroment.set("acc", 2026);

    for line in data.lines() {
        let expr = Expression::from(line);
        expr.evaluate(&mut enviroment);
    }

    println!("Part 1: {}", enviroment.get("acc"));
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
            Variable::Identifier(ident) => {
                assert_eq!(parts.next().unwrap().trim(), "+");
                let rhs = Variable::from(parts.next().unwrap().trim());

                let mut condition: Option<Condition> = None;
                if parts.next().is_some() {
                    let remaining = parts.collect::<Vec<&str>>();
                    condition = Condition::parse(&remaining);
                }

                Expression::Plus(Variable::Identifier(ident), rhs, condition)
            }
            Variable::Number(num) => {
                assert_eq!(parts.next().unwrap().trim(), "-");
                let rhs = Variable::from(parts.next().unwrap().trim());

                let mut condition: Option<Condition> = None;
                if parts.next().is_some() {
                    let remaining = parts.collect::<Vec<&str>>();
                    condition = Condition::parse(&remaining);
                }

                Expression::Minus(Variable::Number(num), rhs, condition)
            }
        }
    }
}
