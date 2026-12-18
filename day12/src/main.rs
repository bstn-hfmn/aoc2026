use ::std::{
    cell::RefCell,
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fmt::Display,
};

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d12").expect("Failed to read input");

    let mut rooms: Vec<Room> = Vec::new();
    let mut lines = data.lines();
    while let Some(line) = lines.next() {
        if let Some(room) = line.strip_prefix("Room") {
            let id = room.trim().chars().nth(1).unwrap();
            assert!(lines.next().unwrap().is_empty());

            let recursive = Grid {
                rows: lines
                    .by_ref()
                    .take_while(|row| !row.is_empty())
                    .map(|row| row.chars().collect())
                    .collect(),
            };

            let mundane = Grid {
                rows: lines
                    .by_ref()
                    .take_while(|row| !row.is_empty())
                    .map(|row| row.chars().map(Tile::from).collect())
                    .collect(),
            };

            rooms.push(Room {
                id,
                recursive,
                mundane,
            });
        }
    }

    let workshop = Workshop::from(rooms);
    println!(
        "Finally?: {:?}",
        workshop.recursive_distance('T', Direction::Left, Direction::Right, 9)
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Direction {
    Up,
    Down,
    Right,
    Left,
}

impl Direction {
    fn all() -> [Direction; 4] {
        [
            Direction::Up,
            Direction::Down,
            Direction::Right,
            Direction::Left,
        ]
    }

    fn offset(&self, cell: Cell) -> Cell {
        match self {
            Direction::Up => Cell(cell.0 - 1, cell.1),
            Direction::Down => Cell(cell.0 + 1, cell.1),
            Direction::Right => Cell(cell.0, cell.1 + 1),
            Direction::Left => Cell(cell.0, cell.1 - 1),
        }
    }

    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Right => Direction::Left,
            Direction::Left => Direction::Right,
        }
    }
}

struct Neighbour<T>(Direction, Option<T>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Cell(usize, usize);

type Row<T> = Vec<T>;
#[derive(Debug, Clone)]
struct Grid<T> {
    rows: Vec<Row<T>>,
}

impl<T: Clone> Grid<T> {
    fn side_length(&self) -> usize {
        self.rows.len()
    }

    fn neighbour(&self, cell: Cell, direction: Direction) -> Option<T> {
        let length = self.side_length();
        let Cell(row, col) = cell;

        match direction {
            Direction::Up if row > 0 => Some(self.rows[row - 1][col].clone()),
            Direction::Down if row < length - 1 => Some(self.rows[row + 1][col].clone()),
            Direction::Right if col < length - 1 => Some(self.rows[row][col + 1].clone()),
            Direction::Left if col > 0 => Some(self.rows[row][col - 1].clone()),
            _ => None,
        }
    }

    fn neighbours(&self, cell: Cell) -> [Neighbour<T>; 4] {
        Direction::all().map(|dir| Neighbour(dir, self.neighbour(cell, dir)))
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.rows {
            for value in row {
                write!(f, "{value}")?;
            }

            writeln!(f)?;
        }

        write!(f, "")
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    #[default]
    Wall,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Path => write!(f, "."),
            Tile::Wall => write!(f, "#"),
        }
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Tile::Path,
            '#' => Tile::Wall,
            _ => unreachable!(),
        }
    }
}

type RoomId = char;

#[derive(Debug, Clone)]
struct Room {
    id: RoomId,
    recursive: Grid<RoomId>,
    mundane: Grid<Tile>,
}

impl Room {
    fn mundane_distances(&self) -> MundanceDistances {
        let mut distances = MundanceDistances::new();

        for direction in Direction::all() {
            for other in Direction::all().into_iter().filter(|&d| d != direction) {
                let distance = self.mundane_distance(direction, other);
                distances
                    .entry(direction)
                    .or_default()
                    .insert(other, distance);
            }
        }

        distances
    }

    fn mundane_distance(&self, from: Direction, to: Direction) -> Option<usize> {
        let from: Cell = self.opening(from);
        let to: Cell = self.opening(to);

        let mut queue: VecDeque<(Cell, usize)> = VecDeque::from([(from, 0)]);
        let mut visited: HashSet<Cell> = HashSet::new();

        while let Some((cell, distance)) = queue.pop_front() {
            let neighbours = self.mundane.neighbours(cell);
            let neighbours = neighbours
                .iter()
                .filter(|Neighbour(_, tile)| tile.is_some_and(|t| t != Tile::Wall))
                .map(|Neighbour(dir, tile)| (dir, tile.unwrap()));

            if Cell::eq(&cell, &to) {
                return Some(distance);
            }

            for (direction, _) in neighbours {
                let offset: Cell = direction.offset(cell);
                if !visited.insert(offset) {
                    continue;
                }

                queue.push_back((offset, distance + 1));
            }
        }

        None
    }

    fn opening(&self, dir: Direction) -> Cell {
        let length = self.mundane.side_length() - 1;
        match dir {
            Direction::Up => Cell(0, length / 2),
            Direction::Down => Cell(length, length / 2),
            Direction::Right => Cell(length / 2, length),
            Direction::Left => Cell(length / 2, 0),
        }
    }
}

type MundanceDistances = HashMap<Direction, HashMap<Direction, Option<usize>>>;
type MundanceDistanceCache = HashMap<RoomId, MundanceDistances>;

type CacheKey = (RoomId, Direction, Direction, usize);
type RecursiveDistanceCache = HashMap<CacheKey, Option<usize>>;

struct Workshop {
    rooms: HashMap<RoomId, Room>,
    distances: MundanceDistanceCache,
    cache: RefCell<RecursiveDistanceCache>,
}

impl Workshop {
    fn get_mundane_distance(&self, room: RoomId, from: Direction, to: Direction) -> Option<usize> {
        *self.distances.get(&room)?.get(&from)?.get(&to)?
    }

    fn recursive_distance(
        &self,
        rid: RoomId,
        from: Direction,
        to: Direction,
        recursions: usize,
    ) -> Option<usize> {
        if recursions == 0 {
            return self.get_mundane_distance(rid, from, to);
        }

        let key: CacheKey = (rid, from, to, recursions);
        let cached = self.cache.borrow().get(&key).copied();
        if let Some(result) = cached {
            return result;
        }

        let room: &Room = self.rooms.get(&rid)?;
        let recursive: &Grid<RoomId> = &room.recursive;

        let exit = room.opening(to);
        let mut visited: HashSet<(Cell, Direction)> = HashSet::new();
        let mut queue = BinaryHeap::new();
        queue.push(Reverse((0, room.opening(from), from)));

        while let Some(Reverse((distance, cell, from))) = queue.pop() {
            if !visited.insert((cell, from)) {
                continue;
            }

            let Cell(row, col) = cell;
            let id: RoomId = *recursive.rows.get(row)?.get(col)?;

            if Cell::eq(&cell, &exit) {
                if let Some(dist) = self.recursive_distance(id, from, to, recursions - 1) {
                    self.cache.borrow_mut().insert(key, Some(distance + dist));
                    return Some(distance + dist);
                }

                continue;
            }
            let neighbours = recursive.neighbours(cell);
            let neighbours = neighbours
                .iter()
                .filter(|&Neighbour(dir, id)| id.is_some_and(|_| *dir != from))
                .map(|Neighbour(dir, id)| (dir, id.unwrap()));

            for (&dir, _) in neighbours {
                if let Some(dist) = self.recursive_distance(id, from, dir, recursions - 1) {
                    queue.push(Reverse((
                        distance + dist + 1,
                        dir.offset(cell),
                        dir.opposite(),
                    )));
                }
            }
        }

        self.cache.borrow_mut().insert(key, None);
        None
    }
}

impl From<Vec<Room>> for Workshop {
    fn from(value: Vec<Room>) -> Self {
        let rooms = value
            .into_iter()
            .map(|room| (room.id, room))
            .collect::<HashMap<RoomId, Room>>();

        let distances = rooms
            .iter()
            .map(|(rid, room)| (*rid, room.mundane_distances()))
            .collect();

        Workshop {
            rooms,
            distances,
            cache: RefCell::new(HashMap::default()),
        }
    }
}
