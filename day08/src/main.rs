use ::std::collections::HashMap;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d08").expect("Failed to read input");

    let mut password: Password = Password::default();
    for line in data.lines() {
        if let Some(seed) = line.strip_prefix("Seed:") {
            password.seed = String::from(seed.trim());
        } else if let Some(start) = line.strip_prefix("Password start:") {
            password.start = start
                .trim()
                .parse::<usize>()
                .expect("Failed to parse password start");
        } else if let Some(length) = line.strip_prefix("Password length:") {
            password.length = length
                .trim()
                .parse::<usize>()
                .expect("Failed to parse password length");
        }
    }

    let extended: String = password.extended();
    println!("Part 1: {}", extended);

    password.start += 100000000000000;

    let extended: String = password.extended();
    println!("Part 2: {}", extended);
}

#[derive(Debug, Default)]
struct Password {
    seed: String,
    start: usize,
    length: usize,
}

impl Password {
    fn len_at(&self, n: usize) -> usize {
        self.seed.len() + (n * (n + 1)) / 2
    }

    fn step_at(&self, idx: usize) -> usize {
        let len = self.seed.len() as f64;
        (((-1.0 + (1.0 + 8.0 * (idx as f64 - len)).sqrt()) / 2.0).floor() + 1.0) as usize
    }

    fn get_origin_index_of(&self, index: usize) -> usize {
        let n = self.step_at(index);

        let lp = self.len_at(n.saturating_sub(1));
        let high = lp + (n - 1);
        (high - index) + (n - 1)
    }

    fn extended(&self) -> String {
        let start = self.start - 1;
        let end = (self.start + self.length) - 1;

        let mut mapping: HashMap<usize, usize> = HashMap::new();
        for index in start..end {
            let n = self.step_at(index);
            if n == 0 {
                continue;
            }

            let to = self.get_origin_index_of(index);

            let mut origin = to;
            while !mapping.contains_key(&origin) && origin >= self.seed.len() {
                let calculated = self.get_origin_index_of(origin);
                mapping.insert(origin, calculated);
                origin = calculated;
            }

            mapping.insert(index, to);
        }

        let chars: Vec<char> = self.seed.chars().collect();
        let mut result: String = String::new();
        for index in start..end {
            let mut to = *mapping.get(&index).unwrap();
            while mapping.contains_key(&to) {
                to = *mapping.get(&to).unwrap();
            }

            result.push(chars[to]);
        }

        result
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_password_origin_index() {
        let password: Password = Password {
            seed: String::from("abcde"),
            start: 60,
            length: 8,
        };

        let end = password.start + password.length;
        let mut mapping: HashMap<usize, usize> = HashMap::new();
        for index in 0..end {
            let n = password.step_at(index);
            if n == 0 {
                continue;
            }

            let to = password.get_origin_index_of(index);
            mapping.insert(index, to);
        }

        let value_of = |key: usize| *mapping.get(&key).unwrap();

        assert_eq!(value_of(5), 0);
        assert_eq!(value_of(6), 2);
        assert_eq!(value_of(7), 1);
        assert_eq!(value_of(8), 4);
        assert_eq!(value_of(9), 3);
        assert_eq!(value_of(10), 2);
    }
}
