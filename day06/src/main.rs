use ::std::collections::{HashMap, HashSet, VecDeque};

type Lights = HashMap<usize, HashSet<usize>>;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d06").expect("Failed to read input");

    let mut lights: Lights = HashMap::new();
    for line in data.lines() {
        let parts: Vec<&str> = line.split("-").collect();
        let id: usize = parts
            .first()
            .expect("Light entry has no id")
            .parse()
            .unwrap();

        let connected: HashSet<usize> = parts
            .last()
            .expect("Light entry has no connections")
            .split(",")
            .map(|t| t.trim().parse().unwrap())
            .collect();

        for connection in &connected {
            lights
                .entry(*connection)
                .and_modify(|c| {
                    c.insert(id);
                })
                .or_insert(HashSet::from([id]));
        }

        lights
            .entry(id)
            .and_modify(|c| {
                c.extend(connected.clone());
            })
            .or_insert(connected);
    }

    let center: usize = lights
        .iter()
        .min_by_key(|&(id, _)| eccentricity(*id, &lights))
        .map(|(id, _)| *id)
        .unwrap();

    println!("Part 1: {center}");
}

fn eccentricity(id: usize, lights: &Lights) -> usize {
    let mut max: usize = 0;
    let mut seen: HashSet<usize> = HashSet::from([id]);
    let mut stack: VecDeque<(usize, usize)> = VecDeque::from([(id, 0)]);

    while let Some((light, dist)) = stack.pop_front() {
        max = max.max(dist);
        let connections = lights.get(&light).unwrap();

        for connection in connections {
            if !seen.insert(*connection) {
                continue;
            }

            stack.push_back((*connection, dist + 1));
        }
    }

    max
}
