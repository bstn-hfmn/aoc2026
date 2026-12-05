use ::std::{collections::HashSet, fmt::Display};

fn main() {
    let data = std::fs::read_to_string("../input/aoc2026_d04").expect("Failed to read input");

    let mut sum: usize = 0;
    for line in data.lines() {
        let sequence = InstructionSequence::from(line);
        let shortest = sequence
            .shortest_sequence()
            .expect("Failed to get shortest sequence");

        sum += shortest.length();
    }

    println!("Part 1: {sum}");
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

impl From<char> for Instruction {
    fn from(value: char) -> Self {
        match value {
            'r' => Instruction::Red,
            'o' => Instruction::Orange,
            'y' => Instruction::Yellow,
            'g' => Instruction::Green,
            'b' => Instruction::Blue,
            'v' => Instruction::Violet,
            '?' => Instruction::Wildcard,
            _ => panic!("Unknown Instruction: '{value}'"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
struct InstructionSequence {
    instructions: Vec<Instruction>,
}

impl InstructionSequence {
    fn is_ambiguous(&self) -> bool {
        self.instructions.contains(&Instruction::Wildcard)
    }

    fn length(&self) -> usize {
        self.instructions.len()
    }

    fn constructible_from(&self, seq: &InstructionSequence) -> bool {
        if seq.is_ambiguous() {
            panic!(
                "Trying to construct from an ambiguous sequence: ('{:?}')",
                seq
            );
        }

        if seq.instructions.is_empty() {
            false
        } else {
            !seq.instructions
                .iter()
                .cycle()
                .zip(&self.instructions)
                .any(|(a, b)| *a != *b && *b != Instruction::Wildcard)
        }
    }

    fn shortest_sequence(&self) -> Option<InstructionSequence> {
        let known: HashSet<Instruction> = self
            .instructions
            .iter()
            .copied()
            .filter(|i| *i != Instruction::Wildcard)
            .collect();

        if known.is_empty() {
            return Some(InstructionSequence::from("r"));
        }

        let mut shortest: Option<InstructionSequence> = None;
        let mut stack: Vec<InstructionSequence> = known
            .iter()
            .copied()
            .map(|i| InstructionSequence::from(vec![i]))
            .collect();

        while let Some(sequence) = stack.pop() {
            if self.constructible_from(&sequence)
                && (shortest
                    .as_ref()
                    .is_some_and(|shortest| sequence.length() < shortest.length())
                    || shortest.is_none())
            {
                shortest = Some(sequence.clone());
            }

            if sequence.length() >= self.length() {
                continue;
            }

            for instruction in &known {
                let mut snapshot = sequence.clone();
                snapshot.instructions.push(*instruction);

                stack.push(snapshot);
            }
        }

        shortest
    }
}

impl Display for InstructionSequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.instructions)
    }
}

impl From<Vec<Instruction>> for InstructionSequence {
    fn from(value: Vec<Instruction>) -> Self {
        InstructionSequence {
            instructions: value,
        }
    }
}

impl From<String> for InstructionSequence {
    fn from(value: String) -> Self {
        InstructionSequence {
            instructions: value.chars().map(Instruction::from).collect(),
        }
    }
}

impl<'a> From<&'a str> for InstructionSequence {
    fn from(value: &'a str) -> Self {
        InstructionSequence::from(value.to_owned())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_constructible_from() {
        let s0 = InstructionSequence::from("??b?????");
        assert!(s0.constructible_from(&InstructionSequence::from("b")));
        assert!(s0.constructible_from(&InstructionSequence::from("rgb")));

        assert!(!s0.constructible_from(&InstructionSequence::from("rbg")));
        assert!(!s0.constructible_from(&InstructionSequence::from("r")));
        assert!(!s0.constructible_from(&InstructionSequence::from("")));

        let s1 = InstructionSequence::from("rgbrgbrgbr");
        assert!(s1.constructible_from(&InstructionSequence::from("rgb")));
        assert!(!s1.constructible_from(&InstructionSequence::from("rg")));
        assert!(!s1.constructible_from(&InstructionSequence::from("rgbo")));

        let s2 = InstructionSequence::from("o??v???y");
        assert!(s2.constructible_from(&InstructionSequence::from("ovyvo")));
    }
}
