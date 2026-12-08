use ::std::collections::{HashMap, HashSet, VecDeque};

type ID = usize;

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d06").expect("Failed to read input");
    let circuit: Circuit = Circuit::from(data.lines());

    let mut distances: HashMap<ID, HashMap<ID, usize>> = HashMap::new();
    for light in circuit.lights.keys() {
        distances.insert(*light, circuit.shortest_distances(*light));
    }

    let Some(center) = distances
        .iter()
        .map(|(id, dst)| (id, dst.values().sum::<usize>()))
        .min_by_key(|&(_, dst)| dst)
        .map(|(id, _)| id)
    else {
        panic!("Failed to find center");
    };

    println!("Part 1: {center}");

    let anchors: HashMap<ID, (usize, usize)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);

    let corners: Vec<(ID, &HashSet<usize>)> = circuit.corners();
    for (tl, _) in &corners {
        let mut adjacent = distances
            .get(tl)
            .unwrap()
            .iter()
            .filter(|&(id, _)| *id != *tl && circuit.is_corner(*id))
            .map(|(id, dst)| (*id, *dst))
            .collect::<Vec<(ID, usize)>>();

        // The two nearest corners are adjacent to our current top-left corner
        adjacent.sort_by_key(|(_, dst)| *dst);
        let adjacent = adjacent
            .iter()
            .copied()
            .take(2)
            .collect::<Vec<(ID, usize)>>();

        for (tr, colspan) in &adjacent {
            let d1: &HashMap<ID, usize> = distances.get(tl).unwrap();
            let d2: &HashMap<ID, usize> = distances.get(tr).unwrap();

            let mut origins = HashSet::new();
            for (id, (xx, yy)) in &anchors {
                let x: i32 = (d1[id] as i32 - d2[id] as i32 + *colspan as i32) / 2;
                let y: i32 = (d1[id] as i32 + d2[id] as i32 - *colspan as i32) / 2;

                origins.insert((*xx as i32 - x, *yy as i32 - y));
            }

            if origins.len() == 1 {
                let (ox, oy) = origins.iter().next().unwrap();
                let x = (d1[&2026] as i32 - d2[&2026] as i32 + *colspan as i32) / 2;
                let y = (d1[&2026] as i32 + d2[&2026] as i32 - *colspan as i32) / 2;

                println!("2026 => {}, {}", ox + x, oy + y);
            }
        }
    }
}

#[derive(Debug)]
struct Circuit {
    lights: HashMap<usize, HashSet<usize>>,
}

impl Circuit {
    fn is_corner(&self, light: ID) -> bool {
        self.lights.get(&light).unwrap().len() == 2
    }

    fn corners(&self) -> Vec<(ID, &HashSet<usize>)> {
        self.lights
            .iter()
            .filter(|&(id, _)| self.is_corner(*id))
            .map(|(id, conns)| (*id, conns))
            .collect()
    }

    fn shortest_distances(&self, light: ID) -> HashMap<ID, usize> {
        let mut seen: HashSet<ID> = HashSet::default();
        let mut queue: VecDeque<(ID, usize)> = VecDeque::from([(light, 0)]);
        let mut distances: HashMap<ID, usize> = HashMap::default();

        while let Some((light, dist)) = queue.pop_front() {
            if !seen.insert(light) {
                continue;
            }

            distances.insert(light, dist);
            let connections = self.lights.get(&light).unwrap();
            for connection in connections {
                queue.push_back((*connection, dist + 1));
            }
        }

        distances
    }
}

impl<'a> From<std::str::Lines<'a>> for Circuit {
    fn from(value: std::str::Lines<'a>) -> Self {
        let mut lights: HashMap<ID, HashSet<ID>> = HashMap::default();

        for line in value {
            let parts: Vec<&str> = line.split("-").collect();
            let id: ID = parts
                .first()
                .expect("Light entry has no id")
                .parse()
                .unwrap();

            let connected: HashSet<ID> = parts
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

        Circuit { lights }
    }
}
