use ::std::cmp::Ordering;

fn main() {
    let program =
        std::fs::read_to_string("../input/aoc2026_d02_p01").expect("Failed to read input");

    let mut steps: usize = 0;
    let mut previous: char = 'r';

    for current in program.chars() {
        steps += num_steps(previous, current);
        previous = current;
    }

    println!("Part 1: {steps}");

    let mut distance: usize = 0;
    let mut pool: Vec<char> = program.chars().collect();
    let mut rearranged: Vec<char> = vec![];

    while !pool.is_empty() {
        let mut max_steps: usize = 0;
        let mut candidate: Option<(usize, char)> = None;

        let last: char = *rearranged.last().unwrap_or(&'r');

        for (idx, character) in pool.iter().enumerate() {
            let steps = num_steps(last, *character);
            if steps > max_steps {
                max_steps = steps;
                candidate = Some((idx, *character));
            }
        }

        if let Some(candidate) = candidate {
            distance += max_steps;
            pool.remove(candidate.0);
            rearranged.push(candidate.1);
        } else {
            panic!("There is no candidate in the pool to rearrange.");
        }
    }

    println!("Part 2: {distance}");
}

fn num_steps(from: char, to: char) -> usize {
    let pattern: String = String::from("roygbv");

    let from_index: usize = pattern.chars().position(|char| char == from).unwrap();
    let to_index: usize = pattern.chars().position(|char| char == to).unwrap();

    match from_index.cmp(&to_index) {
        Ordering::Equal => pattern.len(),
        Ordering::Less => to_index - from_index,
        Ordering::Greater => pattern.len() - (from_index - to_index),
    }
}

#[cfg(test)]
mod test {
    use crate::num_steps;

    #[test]
    fn test_num_steps() {
        assert_eq!(1, num_steps('r', 'o'));
        assert_eq!(6, num_steps('r', 'r'));
        assert_eq!(5, num_steps('b', 'g'));
    }
}
