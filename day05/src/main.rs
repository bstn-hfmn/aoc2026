use ::std::{collections::HashSet, str::FromStr};

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d05").expect("Failed to read input");

    let mut buttons: Vec<Button> = Vec::new();
    for text in data.split_whitespace().collect::<Vec<&str>>() {
        buttons.push(Button::from_str(text).unwrap());
    }

    let microwave = Microwave::from(buttons);

    let reachable_low: Vec<i32> = microwave.reachable_digits_by_presses(3);
    println!("Part 1: {}", reachable_low.iter().sum::<i32>());

    let reachable_all: Vec<i32> = microwave.reachable();
    println!("Part 2: {}", reachable_all.iter().sum::<i32>());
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
    fn press(&self, display: &str, button: &Button) -> String {
        let mut result: String = String::from(display);

        match button {
            Button::Octal => {
                let number: i32 = result.parse().expect("Failed to parse for octal");
                let octal: String = format!("{number:o}");
                if octal.len() <= 4 {
                    result.clear();
                    result.push_str(&format!("{number:o}"));
                }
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
                    let mut temporary: String = result.clone();
                    temporary.push_str(&i.to_string());

                    if temporary.len() <= 4 {
                        result = temporary;
                    }
                }
            }

            Button::Multiply(i) => {
                let number: i32 = result.parse().expect("Failed to parse for multiply");
                let product: i32 = number * i;

                if product <= 9999 {
                    result.clear();
                    result.push_str(&product.to_string());
                }
            }

            Button::Divide(i) => {
                let number: i32 = result.parse().expect("Failed to parse for multiply");
                let product: i32 = number / i;

                if product <= 9999 {
                    result.clear();
                    result.push_str(&product.to_string());
                }
            }

            Button::Swap(from, to) => {
                let swapped: String = result.replace(&from.to_string(), &to.to_string());
                if swapped.len() <= 4 {
                    result = swapped;
                }
            }
        }

        result
    }

    fn reachable(&self) -> Vec<i32> {
        let mut seen = HashSet::from([String::from("0")]);
        let mut stack = Vec::from([String::from("0")]);
        let mut reachable = HashSet::from([0]);

        while let Some(state) = stack.pop() {
            for button in &self.buttons {
                let display = self.press(&state, button);

                if let Ok(value) = display.parse::<i32>() {
                    reachable.insert(value);
                }

                if seen.insert(display.clone()) {
                    stack.push(display);
                }
            }
        }

        let mut result: Vec<i32> = reachable.into_iter().collect();
        result.sort_unstable();
        result
    }

    fn reachable_digits_by_presses(&self, presses: usize) -> Vec<i32> {
        let mut reachable = HashSet::from([0]);
        let mut states: HashSet<String> = HashSet::from([String::from("0")]);

        for _ in 0..presses {
            let mut next: HashSet<String> = HashSet::new();

            for state in &states {
                for button in &self.buttons {
                    let display = self.press(state, button);
                    if let Ok(value) = display.parse::<i32>() {
                        reachable.insert(value);
                    }

                    next.insert(display);
                }
            }

            states = next;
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
