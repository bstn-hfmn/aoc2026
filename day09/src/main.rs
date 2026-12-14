use ::std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::{Debug, Display},
    rc::Rc,
};

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d09").expect("Failed to read input");

    let mut board = Mainboard::from(data.lines());

    let coordinates = Rc::clone(&board.coordinates);
    loop {
        match board.deduce(coordinates.iter()) {
            Ok(_) => continue,
            Err(Deduction::Exhausted) => break,
            Err(Deduction::Shorted) => panic!("Board is shorted"),
            Err(Deduction::Unsolvable) => panic!("Board is unsolvable"),
        }
    }

    println!("time (deduced): {}", board.print_time());

    board.repair();
    println!("time (repaired): {}", board.print_time());
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    Corner(Direction),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Direction(u8);

impl Direction {
    const LEFT: Self = Self(0b0001);
    const RIGHT: Self = Self(0b0010);
    const BELOW: Self = Self(0b0100);
    const ABOVE: Self = Self(0b1000);

    const BELOW_RIGHT: Self = Self(Direction::BELOW.0 | Direction::RIGHT.0);
    const BELOW_LEFT: Self = Self(Direction::BELOW.0 | Direction::LEFT.0);

    const ABOVE_RIGHT: Self = Self(Direction::ABOVE.0 | Direction::RIGHT.0);
    const ABOVE_LEFT: Self = Self(Direction::ABOVE.0 | Direction::LEFT.0);

    fn opposite(self) -> Self {
        Self(((self.0 & 0b0101) << 1) | ((self.0 & 0b1010) >> 1))
    }

    fn perpendicular(self) -> Self {
        Self(!self.0 & 0b1111)
    }

    fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    fn directions(self) -> impl Iterator<Item = Self> {
        [Self::LEFT, Self::RIGHT, Self::BELOW, Self::ABOVE]
            .into_iter()
            .filter(move |direction| self.contains(*direction))
    }

    fn components(self) -> Option<(Self, Self)> {
        let mut directions = self.directions();
        Some((directions.next()?, directions.next()?))
    }

    fn offset(self, cell: Cell) -> Cell {
        match self {
            Direction::LEFT => Cell(cell.0, cell.1 - 1),
            Direction::RIGHT => Cell(cell.0, cell.1 + 1),

            Direction::BELOW => Cell(cell.0 + 1, cell.1),
            Direction::ABOVE => Cell(cell.0 - 1, cell.1),

            Direction::BELOW_LEFT => Cell(cell.0 + 1, cell.1 - 1),
            Direction::BELOW_RIGHT => Cell(cell.0 + 1, cell.1 + 1),

            Direction::ABOVE_LEFT => Cell(cell.0 - 1, cell.1 - 1),
            Direction::ABOVE_RIGHT => Cell(cell.0 - 1, cell.1 + 1),

            _ => Cell(cell.0, cell.1),
        }
    }
}

impl From<Trace> for Direction {
    fn from(value: Trace) -> Self {
        match value {
            Trace::Obstruction => Direction(0),
            Trace::Damaged => Direction(0),
            Trace::Vertical => Direction::ABOVE | Direction::BELOW,
            Trace::Horizontal => Direction::LEFT | Direction::RIGHT,
            Trace::Corner(direction) => direction,
        }
    }
}

impl Debug for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Direction")
            .field(match *self {
                Direction::BELOW => &"Below",
                Direction::ABOVE => &"Above",
                Direction::RIGHT => &"Right",
                Direction::LEFT => &"Left",
                Direction::BELOW_RIGHT => &"Below Right",
                Direction::BELOW_LEFT => &"Below Left",
                Direction::ABOVE_RIGHT => &"Above Right",
                Direction::ABOVE_LEFT => &"Above Left",
                _ => &"UNK",
            })
            .finish()
    }
}

impl std::ops::BitOr for Direction {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Direction {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl Trace {
    fn print_time(&self) -> usize {
        match self {
            Trace::Obstruction => 0,
            Trace::Damaged => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::Corner(dir) if *dir == (Direction::BELOW_RIGHT) => 5,
            Trace::Corner(dir) if *dir == (Direction::BELOW_LEFT) => 7,
            Trace::Corner(dir) if *dir == (Direction::ABOVE_RIGHT) => 11,
            Trace::Corner(dir) if *dir == (Direction::ABOVE_LEFT) => 13,
            _ => unreachable!(),
        }
    }

    fn connections(&self) -> Direction {
        match self {
            Trace::Horizontal => Direction::LEFT | Direction::RIGHT,
            Trace::Vertical => Direction::ABOVE | Direction::BELOW,
            Trace::Corner(d) => *d,
            _ => Direction(0),
        }
    }

    fn connectable(&self, port: Direction, other: &Trace) -> bool {
        self.connections().contains(port) && other.connections().contains(port.opposite())
    }
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '.' => Trace::Damaged,
            '#' => Trace::Obstruction,
            '|' => Trace::Vertical,
            '-' => Trace::Horizontal,
            'F' => Trace::Corner(Direction::BELOW | Direction::RIGHT),
            '7' => Trace::Corner(Direction::BELOW | Direction::LEFT),
            'L' => Trace::Corner(Direction::ABOVE | Direction::RIGHT),
            'J' => Trace::Corner(Direction::ABOVE | Direction::LEFT),
            _ => unreachable!("No trace for '{value}'"),
        }
    }
}

#[derive(Debug, Clone)]
struct Mainboard {
    num_connectable: usize,
    coordinates: Rc<[Cell]>,
    board: Vec<Vec<Trace>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Cell(usize, usize);

enum Deduction {
    Shorted,
    Exhausted,
    Unsolvable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Modification {
    cell: Cell,
    from: Trace,
    to: Trace,
}

impl Mainboard {
    fn print_time(&self) -> usize {
        self.board
            .iter()
            .enumerate()
            .map(|(rid, row)| {
                row.iter()
                    .enumerate()
                    .map(|(cid, trace)| Trace::print_time(trace) * (1 + rid + (cid * 1000)))
                    .sum::<usize>()
            })
            .sum()
    }

    fn get(&self, cell: Cell) -> Option<&Trace> {
        self.board.get(cell.0)?.get(cell.1)
    }

    fn dimensions(&self) -> (usize, usize) {
        (self.board.len(), self.board[0].len())
    }

    fn neighbours(&self, cell: Cell) -> HashMap<Direction, Trace> {
        let (num_rows, num_columns) = self.dimensions();

        let Cell(row, column) = cell;
        let candidates = [
            (Direction::ABOVE, Cell(row.saturating_sub(1), column)),
            (Direction::BELOW, Cell(row.saturating_add(1), column)),
            (Direction::LEFT, Cell(row, column.saturating_sub(1))),
            (Direction::RIGHT, Cell(row, column.saturating_add(1))),
        ];

        let mut neighbours: HashMap<Direction, Trace> = HashMap::new();
        for (direction, cell) in candidates {
            match direction {
                Direction::ABOVE if row == 0 => continue,
                Direction::BELOW if row >= (num_rows - 1) => continue,
                Direction::LEFT if column == 0 => continue,
                Direction::RIGHT if column >= (num_columns - 1) => continue,
                _ => {}
            };

            neighbours.insert(direction, *self.get(cell).unwrap());
        }

        neighbours
    }

    fn placeables(&self, cell: Cell) -> Vec<Trace> {
        let neighbours = self.neighbours(cell);
        let candidates = [
            Trace::Horizontal,
            Trace::Vertical,
            Trace::Corner(Direction::BELOW_RIGHT),
            Trace::Corner(Direction::BELOW_LEFT),
            Trace::Corner(Direction::ABOVE_LEFT),
            Trace::Corner(Direction::ABOVE_RIGHT),
        ];

        candidates
            .into_iter()
            .filter_map(|candidate| {
                let outgoing = Direction::from(candidate);
                let (d0, d1) = outgoing.components()?;

                let out1 = neighbours.get(&d0)?;
                let out2 = neighbours.get(&d1)?;

                let (o0, o1) = outgoing.perpendicular().components()?;
                let opposite = [o0, o1].into_iter().all(|direction| {
                    neighbours
                        .get(&direction)
                        .is_none_or(|trace| !trace.connections().contains(direction.opposite()))
                });

                let connects_out1 = candidate.connectable(d0, out1);
                let connects_out2 = candidate.connectable(d1, out2);

                let outgoing = (connects_out1 || *out1 == Trace::Damaged)
                    && (connects_out2 || *out2 == Trace::Damaged);

                (opposite && outgoing).then_some(candidate)
            })
            .collect()
    }

    fn deduce<'a>(
        &mut self,
        cells: impl Iterator<Item = &'a Cell>,
    ) -> Result<Vec<Cell>, Deduction> {
        let mut changed: Vec<Cell> = Vec::new();
        for cell in cells.copied() {
            let Cell(row, col) = cell;
            if self.board[row][col] != Trace::Damaged {
                continue;
            }

            let placeables = self.placeables(cell);
            match placeables.as_slice() {
                [] => return Err(Deduction::Unsolvable),
                [only] => {
                    changed.push(cell);
                    self.board[row][col] = *only;

                    if self.is_shorted(cell) {
                        for change in changed {
                            self.board[change.0][change.1] = Trace::Damaged;
                        }

                        return Err(Deduction::Shorted);
                    }
                }
                _ => continue,
            }
        }

        if changed.is_empty() {
            Err(Deduction::Exhausted)
        } else {
            Ok(changed)
        }
    }

    fn is_shorted(&self, start: Cell) -> bool {
        let Some(mut dir) = self.board[start.0][start.1]
            .connections()
            .directions()
            .next()
        else {
            return false;
        };

        let (mut cell, mut len) = (start, 1);
        loop {
            let next = dir.offset(cell);
            let back = dir.opposite();

            if next == start {
                let trace = self.board[start.0][start.1];
                return trace.connections().contains(back) && len < self.num_connectable;
            }

            if let Some(trace) = self.get(next)
                && trace.connections().contains(back)
                && let Some(out) = trace.connections().directions().find(|&dir| dir != back)
            {
                cell = next;
                dir = out;
                len += 1;
            } else {
                return false;
            }
        }
    }

    fn get_damaged(&self) -> Option<Vec<Cell>> {
        let damaged = self
            .coordinates
            .iter()
            .copied()
            .filter(|&Cell(row, col)| self.board[row][col] == Trace::Damaged)
            .collect::<Vec<Cell>>();
        if damaged.is_empty() {
            None
        } else {
            Some(damaged)
        }
    }

    fn repair(&mut self) {
        if let Some(damaged) = self.get_damaged() {
            let mut stack: Vec<(Mainboard, Cell)> = Vec::new();
            let Cell(row, col) = *damaged.first().unwrap();

            let placeables = self.placeables(Cell(row, col));
            for placeable in placeables {
                let mut attempt = self.clone();
                attempt.board[row][col] = placeable;
                stack.push((attempt, Cell(row, col)));
            }

            while let Some((mut board, cell)) = stack.pop() {
                match board.deduce(damaged.iter()) {
                    Ok(_) => {
                        if board.is_shorted(cell) {
                            continue;
                        } else {
                            if let Some(d) = board.get_damaged() {
                                let Cell(br, bc) = *d.first().unwrap();
                                let placeables = board.placeables(Cell(br, bc));
                                for placeable in placeables {
                                    let mut attempt = board.clone();
                                    attempt.board[br][bc] = placeable;
                                    stack.push((attempt, Cell(br, bc)));
                                }
                            } else {
                                self.board = board.board;
                                break;
                            }
                        }
                    }
                    Err(Deduction::Exhausted) => {
                        if let Some(d) = board.get_damaged() {
                            let Cell(br, bc) = *d.first().unwrap();
                            let placeables = board.placeables(Cell(br, bc));
                            for placeable in placeables {
                                let mut attempt = board.clone();
                                attempt.board[br][bc] = placeable;
                                stack.push((attempt, Cell(br, bc)));
                            }
                        } else {
                            self.board = board.board;
                            break;
                        }
                    }
                    Err(Deduction::Shorted) => continue,
                    Err(Deduction::Unsolvable) => continue,
                }
            }

            if self.board[row][col] == Trace::Damaged {
                panic!("Board is unsolvable");
            }
        }
    }
}

impl<'a> From<std::str::Lines<'a>> for Mainboard {
    fn from(lines: std::str::Lines<'a>) -> Self {
        let board = lines
            .map(|l| l.chars().map(Trace::from).collect::<Vec<_>>())
            .collect::<Vec<_>>();

        let num_connectable = board
            .iter()
            .flatten()
            .filter(|&&t| t != Trace::Obstruction)
            .count();

        let coordinates = board
            .iter()
            .enumerate()
            .flat_map(|(row, traces)| {
                traces
                    .iter()
                    .enumerate()
                    .map(move |(col, _)| Cell(row, col))
            })
            .collect::<Vec<_>>();

        Mainboard {
            board,
            num_connectable,
            coordinates: coordinates.into(),
        }
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.board {
            let mut builder: String = String::new();
            for trace in row {
                match trace {
                    Trace::Damaged => builder.push('.'),
                    Trace::Obstruction => builder.push('#'),
                    Trace::Vertical => builder.push('|'),
                    Trace::Horizontal => builder.push('-'),
                    Trace::Corner(dir) if *dir == (Direction::BELOW_RIGHT) => builder.push('F'),
                    Trace::Corner(dir) if *dir == (Direction::BELOW_LEFT) => builder.push('7'),
                    Trace::Corner(dir) if *dir == (Direction::ABOVE_RIGHT) => builder.push('L'),
                    Trace::Corner(dir) if *dir == (Direction::ABOVE_LEFT) => builder.push('J'),
                    _ => unreachable!(),
                }
            }
            writeln!(f, "{builder}")?;
        }

        write!(f, "")
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_print_time() {
        let mut data: &str = "F-7\n|#|\nL-J";
        let mut board = Mainboard::from(data.lines());
        assert_eq!(board.print_time(), 50104);

        data = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        board = Mainboard::from(data.lines());
        assert_eq!(board.print_time(), 1853455);
    }

    #[test]
    fn test_connectable() {
        let mut t0 = Trace::Horizontal;
        let mut t1 = Trace::Horizontal;

        assert!(t0.connectable(Direction::LEFT, &t1));
        assert!(t0.connectable(Direction::RIGHT, &t1));

        assert!(!t0.connectable(Direction::ABOVE, &t1));
        assert!(!t0.connectable(Direction::BELOW, &t1));

        t0 = Trace::Corner(Direction::ABOVE_RIGHT);
        assert!(t1.connectable(Direction::LEFT, &t0));
        assert!(!t1.connectable(Direction::RIGHT, &t0));

        t1 = Trace::Vertical;
        assert!(t1.connectable(Direction::BELOW, &t0));
        assert!(!t1.connectable(Direction::ABOVE, &t0));
    }
}
