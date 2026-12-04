use ::std::collections::HashMap;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d01_p01").expect("Failed to read input");

    let lines = data.lines();
    let mut mapping = HashMap::<u32, u32>::new();

    for line in lines {
        let parsed: u32 = line
            .parse()
            .unwrap_or_else(|_| panic!("Failed to parse line: {line}"));

        let value = mapping.entry(parsed).or_insert(0);
        *value = value.saturating_add(1);
    }

    let mut vector: Vec<(u32, u32)> = mapping.into_iter().collect();
    vector.sort_by_key(|&(_, occurrences)| std::cmp::Reverse(occurrences));

    let p1 = vector
        .iter()
        .take(3)
        .fold(1, |product, &(id, _)| product * id);

    println!("Part 1: {p1}");

    let p2 = vector
        .iter()
        .rev()
        .take(3)
        .fold(1, |product, &(id, _)| product * id);

    println!("Part 2: {p2}");
}
