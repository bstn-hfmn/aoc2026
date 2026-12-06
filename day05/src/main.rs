use ::std::{collections::HashSet, str::FromStr};

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d05").expect("Failed to read input");

    let mut buttons: Vec<Button> = Vec::new();
    for text in data.split_whitespace().collect::<Vec<&str>>() {
        buttons.push(Button::from_str(text).unwrap());
    }

    let microwave = Microwave::from(buttons);
    let reachable: Vec<i32> = microwave.reachable_digits_by_presses(3);
    println!("Part 1: {}", reachable.iter().sum::<i32>());
}

#[derive(Debug)]
enum Button {
    Number(i32),
    Multiply(i32),
    Divide(i32),
    Swap(i32, i32),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "[oct]" {
            return Ok(Button::Octal);
        }
        if value == "[bksp]" {
            return Ok(Button::Backspace);
        }

        let inner = value
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("invalid button: {value}"))?;

        if let Some(n) = inner.strip_prefix('*') {
            return Ok(Button::Multiply(
                n.parse().map_err(|_| format!("invalid number: {n}"))?,
            ));
        }
        if let Some(n) = inner.strip_prefix('/') {
            return Ok(Button::Divide(
                n.parse().map_err(|_| format!("invalid number: {n}"))?,
            ));
        }
        if let Some((a, b)) = inner.split_once("->") {
            let a = a.parse().map_err(|_| format!("invalid number: {a}"))?;
            let b = b.parse().map_err(|_| format!("invalid number: {b}"))?;
            return Ok(Button::Swap(a, b));
        }

        Ok(Button::Number(
            inner
                .parse()
                .map_err(|_| format!("invalid number: {inner}"))?,
        ))
    }
}

#[derive(Debug)]
struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn run_once(&self, indices: &[usize]) -> i32 {
        let mut result: String = String::from("0");

        for index in indices {
            match &self.buttons[*index] {
                Button::Octal => {
                    let number: i32 = result.parse().expect("Failed to parse for octal");
                    result.clear();
                    result.push_str(&format!("{number:o}"));
                }

                Button::Backspace => {
                    if result.len() == 1 {
                        result.clear();
                        result.push('0');
                    } else {
                        result.pop();
                    }
                }

                Button::Number(i) => {
                    if result.len() == 1 && result.starts_with("0") {
                        result.clear();
                        result.push_str(&i.to_string());
                    } else {
                        result.push_str(&i.to_string());
                    }
                }

                Button::Multiply(i) => {
                    let number: i32 = result.parse().expect("Failed to parse for multiply");
                    let product: i32 = number * i;

                    result.clear();
                    result.push_str(&product.to_string());
                }

                Button::Divide(i) => {
                    let number: i32 = result.parse().expect("Failed to parse for multiply");
                    let product: i32 = number / i;

                    result.clear();
                    result.push_str(&product.to_string());
                }

                Button::Swap(from, to) => {
                    result = result.replace(&from.to_string(), &to.to_string());
                }
            };
        }

        result.parse().expect("Failed to parse the final result")
    }

    fn reachable_digits_by_presses(&self, presses: usize) -> Vec<i32> {
        let mut stack: Vec<Vec<usize>> = (0..self.buttons.len()).map(|index| vec![index]).collect();
        let mut reachable = HashSet::new();

        while let Some(indices) = stack.pop() {
            reachable.insert(self.run_once(&indices));
            if indices.len() >= presses {
                continue;
            }

            for index in 0..self.buttons.len() {
                let mut permuated: Vec<usize> = indices.clone();
                permuated.push(index);

                stack.push(permuated);
            }
        }

        let mut result: Vec<i32> = reachable.into_iter().collect();
        result.sort_unstable();
        result
    }
}

impl From<Vec<Button>> for Microwave {
    fn from(value: Vec<Button>) -> Self {
        Microwave { buttons: value }
    }
}
