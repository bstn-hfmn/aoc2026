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
    println!(
        "Part 1: {}",
        extended
            .chars()
            .skip(password.start.saturating_sub(1))
            .take(password.length)
            .collect::<String>()
    );
}

#[derive(Debug, Default)]
struct Password {
    seed: String,
    start: usize,
    length: usize,
}

impl Password {
    fn extended(&self) -> String {
        let needed: usize = self.seed.len().max(self.start + self.length);
        if needed == self.seed.len() {
            return self.seed.clone();
        }

        let c: f64 = -2.0 * (needed as f64 - self.seed.len() as f64);
        let x: usize = ((-1.0 + (1.0 - 4.0 * c).sqrt()) / 2.0).ceil() as usize;

        let mut current: String = self.seed.clone();
        for n in 1..=x {
            current.extend(
                current
                    .chars()
                    .skip(n - 1)
                    .take(n)
                    .collect::<String>()
                    .chars()
                    .rev(),
            );
        }

        current
    }
}
