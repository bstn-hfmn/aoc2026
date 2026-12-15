use ::std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d10").expect("Failed to read input");

    let regions: Vec<Region> = data
        .lines()
        .collect::<Vec<_>>()
        .split(|line| line.is_empty())
        .map(Region::from)
        .collect();

    let mut product: usize = 1;
    for region in &regions {
        product *= region
            .shortest_paths()
            .iter()
            .map(|p| p.len())
            .sum::<usize>();
    }

    println!("Part 1: {product:}");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tile {
    Crystal,
    Shelter,
    Robot,

    #[default]
    Path,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Right,
    Left,
}

impl Direction {
    fn offset(&self, cell: Cell) -> Cell {
        match self {
            Self::Up => Cell(cell.0 - 1, cell.1),
            Self::Down => Cell(cell.0 + 1, cell.1),
            Self::Right => Cell(cell.0, cell.1 + 1),
            Self::Left => Cell(cell.0, cell.1 - 1),
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Right => Direction::Left,
            Direction::Left => Direction::Right,
        }
    }
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Up => write!(f, "U"),
            Self::Down => write!(f, "D"),
            Self::Right => write!(f, "R"),
            Self::Left => write!(f, "L"),
        }
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Crystal,
            '.' => Self::Path,
            'S' => Self::Shelter,
            '@' => Self::Robot,
            _ => panic!("Unknown tile: '{value}'"),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Crystal => write!(f, "#"),
            Self::Shelter => write!(f, "S"),
            Self::Robot => write!(f, "@"),
            Self::Path => write!(f, "."),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Cell(usize, usize);

#[derive(Debug)]
struct Region {
    grid: Vec<Vec<Tile>>,
}

struct Neighbour(Direction, Option<Tile>);

impl Region {
    fn cells(&self, needle: Tile) -> Vec<Cell> {
        self.grid
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(c, tile)| (*tile == needle).then_some(Cell(r, c)))
            })
            .collect()
    }

    fn dimensions(&self) -> (usize, usize) {
        (self.grid.len(), self.grid[0].len())
    }

    fn neighbour(&self, cell: Cell, direction: Direction) -> Option<Tile> {
        let (num_rows, num_cols) = self.dimensions();
        let Cell(row, col) = cell;

        match direction {
            Direction::Up if row > 0 => Some(self.grid[row - 1][col]),
            Direction::Down if row < num_rows - 1 => Some(self.grid[row + 1][col]),
            Direction::Right if col < num_cols - 1 => Some(self.grid[row][col + 1]),
            Direction::Left if col > 0 => Some(self.grid[row][col - 1]),
            _ => None,
        }
    }

    fn neighbours(&self, cell: Cell) -> [Neighbour; 4] {
        [
            Direction::Up,
            Direction::Down,
            Direction::Right,
            Direction::Left,
        ]
        .map(|dir| Neighbour(dir, self.neighbour(cell, dir)))
    }

    fn shortest_paths(&self) -> Vec<Vec<Direction>> {
        let robots = self.cells(Tile::Robot);
        let shelters = self.cells(Tile::Shelter);

        let mut visited: HashSet<Cell> = HashSet::new();
        let mut paths: Vec<Vec<Direction>> = Vec::new();
        for robot in &robots {
            if !visited.insert(*robot) {
                continue;
            }

            for shelter in &shelters {
                if let Some(path) = self.shortest_path(*robot, *shelter) {
                    paths.push(path);
                }
            }
        }

        paths
    }

    fn shortest_path(&self, from: Cell, to: Cell) -> Option<Vec<Direction>> {
        let mut distances: HashMap<Cell, usize> = self
            .grid
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .map(move |(c, _)| (Cell(r, c), usize::MAX))
            })
            .collect();

        distances.insert(from, 0);

        let mut found: bool = false;
        let mut visited: HashSet<Cell> = HashSet::new();
        let mut queue: VecDeque<Cell> = VecDeque::from(vec![from]);
        while let Some(cell) = queue.pop_front() {
            if !visited.insert(cell) {
                continue;
            }

            if cell == to {
                found = true;
                break;
            }

            let dist = *distances.get(&cell).unwrap();
            let neighbours = self.neighbours(cell);
            for Neighbour(direction, tile) in neighbours {
                let Some(Tile::Path | Tile::Shelter) = tile else {
                    continue;
                };

                let neighbour: Cell = direction.offset(cell);
                queue.push_back(neighbour);

                let found = dist + 1;
                let current = distances.get(&neighbour).unwrap();

                if found < *current {
                    distances.insert(neighbour, found);
                }
            }
        }

        if !found {
            return None;
        }

        let mut trace: Vec<Direction> = Vec::new();
        let mut cell: Cell = to;
        while cell != from {
            let mut choosen: Option<(Cell, Direction)> = None;
            let mut min_dist: usize = usize::MAX;

            let neighbours = self.neighbours(cell);
            for Neighbour(direction, _) in neighbours {
                let neighbour: Cell = direction.offset(cell);
                let dist: usize = *distances.get(&neighbour).unwrap();
                if dist < min_dist {
                    min_dist = dist;
                    choosen = Some((neighbour, direction));
                }
            }

            if let Some((neighbour, direction)) = choosen {
                cell = neighbour;
                trace.push(direction);
            } else {
                return None;
            }
        }

        trace.reverse();
        Some(trace.iter().map(Direction::opposite).collect())
    }
}

impl From<&[&str]> for Region {
    fn from(lines: &[&str]) -> Self {
        let grid = lines
            .iter()
            .map(|line| line.chars().map(Tile::from).collect())
            .collect::<Vec<Vec<Tile>>>();

        Region { grid }
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.grid {
            for col in row {
                write!(f, "{col}")?;
            }

            writeln!(f)?;
        }

        writeln!(f)
    }
}
