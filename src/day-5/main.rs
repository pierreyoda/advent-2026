use advent_2026_common::{DayPuzzlePart, run_day_puzzle_solver};
use anyhow::{Error, Result, anyhow};
use std::collections::HashSet;

type MicrowaveProgramScalar = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MicrowaveInstruction {
    AddX {
        x: MicrowaveProgramScalar,
    },
    MultiplyByX {
        x: MicrowaveProgramScalar,
    },
    DivideByX {
        x: MicrowaveProgramScalar,
    },
    ReplaceAInstancesByB {
        a: MicrowaveProgramScalar,
        b: MicrowaveProgramScalar,
    },
    ReplaceByOctalRepresentation,
    /// Removes the rightmost digit of the displayed value.
    ///
    /// If the displayed value only had one digit, the value becomes 0 instead.
    ///
    /// If the screen currently shows 26, pushing [bksp] would change the value to 2;
    /// pushing [bksp] a second time would change the value to 0,
    /// and pushing [bksp] again would leave the value as 0.
    Backspace,
}

impl TryFrom<&str> for MicrowaveInstruction {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        // every button is written between square brackets
        let label = value
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| anyhow!("invalid instruction: {value}"))?;

        let parse_scalar = |raw: &str| {
            raw.parse::<MicrowaveProgramScalar>()
                .map_err(|error| anyhow!("invalid number {raw:?} in instruction {value}: {error}"))
        };

        match label {
            "oct" => Ok(MicrowaveInstruction::ReplaceByOctalRepresentation),
            "bksp" => Ok(MicrowaveInstruction::Backspace),
            _ => {
                if let Some(raw_x) = label.strip_prefix('*') {
                    Ok(MicrowaveInstruction::MultiplyByX {
                        x: parse_scalar(raw_x)?,
                    })
                } else if let Some(raw_x) = label.strip_prefix('/') {
                    let x = parse_scalar(raw_x)?;
                    if x == 0 {
                        return Err(anyhow!("invalid instruction, division by zero: {value}"));
                    }
                    Ok(MicrowaveInstruction::DivideByX { x })
                } else if let Some((raw_a, raw_b)) = label.split_once("->") {
                    Ok(MicrowaveInstruction::ReplaceAInstancesByB {
                        a: parse_scalar(raw_a)?,
                        b: parse_scalar(raw_b)?,
                    })
                } else {
                    Ok(MicrowaveInstruction::AddX {
                        x: parse_scalar(label)?,
                    })
                }
            }
        }
    }
}

impl MicrowaveInstruction {
    /// Value displayed after pressing this button while `value` is displayed.
    ///
    /// Fails if the result does not fit in a `MicrowaveProgramScalar`.
    fn apply(&self, value: MicrowaveProgramScalar) -> Result<MicrowaveProgramScalar> {
        // the display never shows leading zeros, so parsing the digits back
        // gives the displayed value (e.g. "09" is displayed as 9, "000" as 0)
        let from_digits = |digits: String| {
            digits
                .parse::<MicrowaveProgramScalar>()
                .map_err(|error| anyhow!("cannot display {digits:?} after {self:?}: {error}"))
        };

        match *self {
            // appends the digits of x; a displayed 0 is replaced by x
            MicrowaveInstruction::AddX { x } => from_digits(format!("{value}{x}")),
            MicrowaveInstruction::MultiplyByX { x } => value
                .checked_mul(x)
                .ok_or_else(|| anyhow!("out of bounds multiplication for: {value} * {x}")),
            // rounded down
            MicrowaveInstruction::DivideByX { x } => value
                .checked_div(x)
                .ok_or_else(|| anyhow!("division by zero for: {value} / {x}")),
            MicrowaveInstruction::ReplaceAInstancesByB { a, b } => {
                from_digits(value.to_string().replace(&a.to_string(), &b.to_string()))
            }
            MicrowaveInstruction::ReplaceByOctalRepresentation => from_digits(format!("{value:o}")),
            // a single digit becomes 0
            MicrowaveInstruction::Backspace => Ok(value / 10),
        }
    }
}

#[derive(Debug)]
struct MicrowaveProgram {
    program_value: MicrowaveProgramScalar,
    program_counter: usize,
    program: Vec<MicrowaveInstruction>,
}

impl TryFrom<String> for MicrowaveProgram {
    type Error = Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Self {
            program_value: Self::INITIAL_PROGRAM_VALUE,
            program_counter: 0,
            program: value
                .split(" ")
                .map(MicrowaveInstruction::try_from)
                .collect::<Result<Vec<_>>>()?,
        })
    }
}

impl MicrowaveProgram {
    const INITIAL_PROGRAM_VALUE: MicrowaveProgramScalar = 0;

    fn run(&mut self) -> Result<MicrowaveProgramScalar> {
        // step() returns false once halted: keep stepping until then
        while self.step()? {}
        Ok(self.program_value)
    }

    /// Execute the instruction at the program counter, then advance to the next one.
    ///
    /// Returns false if to be halted, i.e. when there is no instruction left to execute.
    fn step(&mut self) -> Result<bool> {
        let Some(instruction) = self.program.get(self.program_counter) else {
            return Ok(false);
        };

        self.program_value = instruction.apply(self.program_value)?;
        self.program_counter += 1;

        Ok(self.program_counter < self.program.len())
    }
}

/// Maximum number of button presses when looking for reachable values.
const MAX_BUTTON_PRESSES: usize = 3;

/// Every sequence of at most `MAX_BUTTON_PRESSES` button presses, shortest first.
///
/// The same button can be pressed several times and the order matters, so `n`
/// buttons give `1 + n + n^2 + n^3` sequences, starting with the empty one
/// (no button pressed).
fn program_combinations(instructions: &[MicrowaveInstruction]) -> Vec<Vec<MicrowaveInstruction>> {
    let mut combinations = vec![vec![]];
    // sequences with exactly one press less than the ones being built
    let mut previous_combinations = combinations.clone();
    for _ in 0..MAX_BUTTON_PRESSES {
        let mut next_combinations =
            Vec::with_capacity(previous_combinations.len() * instructions.len());
        for combination in &previous_combinations {
            for instruction in instructions {
                let mut next_combination = combination.clone();
                next_combination.push(*instruction);
                next_combinations.push(next_combination);
            }
        }
        combinations.extend(next_combinations.iter().cloned());
        previous_combinations = next_combinations;
    }
    combinations
}

fn main() -> Result<()> {
    // Part 1
    run_day_puzzle_solver(
        5,
        DayPuzzlePart::One,
        b'\n',
        |input: Vec<MicrowaveProgram>| {
            let program = input.first().ok_or_else(|| anyhow!("no input program"))?;
            // a set, since each distinct reachable value must only be counted once
            let reachable_values = program_combinations(&program.program)
                .into_iter()
                .map(|program| {
                    MicrowaveProgram {
                        program,
                        program_value: MicrowaveProgram::INITIAL_PROGRAM_VALUE,
                        program_counter: 0,
                    }
                    .run()
                })
                .collect::<Result<HashSet<_>>>()?;
            Ok(reachable_values.iter().sum::<MicrowaveProgramScalar>())
        },
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAW_TEST_PROGRAM: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_instruction_parsing() {
        let parse = |raw: &str| MicrowaveInstruction::try_from(raw).unwrap();

        assert_eq!(parse("[9]"), MicrowaveInstruction::AddX { x: 9 });
        assert_eq!(parse("[12]"), MicrowaveInstruction::AddX { x: 12 });
        assert_eq!(parse("[*9]"), MicrowaveInstruction::MultiplyByX { x: 9 });
        assert_eq!(parse("[*11]"), MicrowaveInstruction::MultiplyByX { x: 11 });
        assert_eq!(parse("[/2]"), MicrowaveInstruction::DivideByX { x: 2 });
        assert_eq!(
            parse("[1->9]"),
            MicrowaveInstruction::ReplaceAInstancesByB { a: 1, b: 9 }
        );
        assert_eq!(
            parse("[0->7]"),
            MicrowaveInstruction::ReplaceAInstancesByB { a: 0, b: 7 }
        );
        assert_eq!(
            parse("[oct]"),
            MicrowaveInstruction::ReplaceByOctalRepresentation
        );
        assert_eq!(parse("[bksp]"), MicrowaveInstruction::Backspace);
    }

    #[test]
    fn test_instruction_apply() {
        let apply = |raw: &str, value: MicrowaveProgramScalar| {
            MicrowaveInstruction::try_from(raw)
                .unwrap()
                .apply(value)
                .unwrap()
        };

        // [A]: appends A, a displayed 0 is replaced
        assert_eq!(apply("[3]", 0), 3);
        assert_eq!(apply("[3]", 3), 33);
        assert_eq!(apply("[12]", 5), 512);
        assert_eq!(apply("[0]", 0), 0);
        assert_eq!(apply("[0]", 7), 70);

        // [*A]
        assert_eq!(apply("[*11]", 0), 0);
        assert_eq!(apply("[*11]", 123), 1353);

        // [/A]: rounded down
        assert_eq!(apply("[/7]", 118), 16);
        assert_eq!(apply("[/7]", 16), 2);
        assert_eq!(apply("[/7]", 2), 0);

        // [A->B]: replaces every instance
        assert_eq!(apply("[1->8]", 101), 808);
        assert_eq!(apply("[0->8]", 0), 8);
        assert_eq!(apply("[1->9]", 81), 89);
        assert_eq!(apply("[1->9]", 40), 40);
        assert_eq!(apply("[1->0]", 101), 0);
        assert_eq!(apply("[12->3]", 1212), 33);

        // [oct]
        assert_eq!(apply("[oct]", 123), 173);
        assert_eq!(apply("[oct]", 173), 255);
        assert_eq!(apply("[oct]", 9), 11);
        assert_eq!(apply("[oct]", 0), 0);

        // [bksp]
        assert_eq!(apply("[bksp]", 26), 2);
        assert_eq!(apply("[bksp]", 2), 0);
        assert_eq!(apply("[bksp]", 0), 0);
    }

    #[test]
    fn test_instruction_apply_out_of_bounds() {
        let instruction = |raw: &str| MicrowaveInstruction::try_from(raw).unwrap();
        let max = MicrowaveProgramScalar::MAX;

        assert!(instruction("[9]").apply(max).is_err());
        assert!(instruction("[*2]").apply(max).is_err());
        assert!(instruction("[oct]").apply(max).is_err());
        assert!(instruction("[4->9]").apply(max).is_err());
    }

    #[test]
    fn test_program_step() {
        let mut program = MicrowaveProgram::try_from(RAW_TEST_PROGRAM.to_string()).unwrap();
        assert_eq!(program.program_value, 0);

        // [9] [*9] [/2] [1->9] [oct] [bksp]
        let expected_values = [9, 81, 40, 40, 50, 5];
        for (i, expected_value) in expected_values.into_iter().enumerate() {
            let can_continue = program.step().unwrap();
            assert_eq!(program.program_value, expected_value);
            assert_eq!(program.program_counter, i + 1);
            assert_eq!(can_continue, i < expected_values.len() - 1);
        }

        // stepping a halted program changes nothing
        assert!(!program.step().unwrap());
        assert_eq!(program.program_value, 5);
        assert_eq!(program.program_counter, 6);
    }

    #[test]
    fn test_instruction_parsing_errors() {
        for raw in [
            "", "9", "[9", "9]", "[]", "[*]", "[/]", "[/0]", "[->]", "[1->]", "[->9]", "[x]",
            "[-3]", "[1->x]",
        ] {
            assert!(
                MicrowaveInstruction::try_from(raw).is_err(),
                "{raw:?} should be rejected"
            );
        }
    }

    #[test]
    fn test_program_parsing() {
        assert_eq!(
            MicrowaveProgram::try_from(RAW_TEST_PROGRAM.to_string())
                .unwrap()
                .program,
            vec![
                MicrowaveInstruction::AddX { x: 9 },
                MicrowaveInstruction::MultiplyByX { x: 9 },
                MicrowaveInstruction::DivideByX { x: 2 },
                MicrowaveInstruction::ReplaceAInstancesByB { a: 1, b: 9 },
                MicrowaveInstruction::ReplaceByOctalRepresentation,
                MicrowaveInstruction::Backspace,
            ],
        )
    }

    #[test]
    fn test_program_execution() {
        let case = [
            ("[9]", 9),
            ("[9] [/2] [*9]", 36),
            ("[9] [oct] [bksp]", 1),
            ("[9] [*9] [1->9]", 89),
            ("[9] [9] [oct]", 143),
            (RAW_TEST_PROGRAM, 5),
        ];
        for (raw_program, expected_value) in case {
            assert_eq!(
                MicrowaveProgram::try_from(raw_program.to_string())
                    .unwrap()
                    .run()
                    .unwrap(),
                expected_value
            );
        }
    }

    #[test]
    fn test_program_combinations() {
        let expected_raw_combinations = [
            "[9] [oct] [bksp]",
            "[9] [/2] [/2]",
            "[9] [/2]",
            "[9] [oct] [/2]",
            "[9] [*9] [bksp]",
            "[9]",
            "[9] [oct]",
            "[9] [oct] [oct]",
            "[9] [/2] [*9]",
            "[9] [*9] [/2]",
            "[9] [9] [/2]",
            "[9] [*9]",
            "[9] [*9] [1->9]",
            "[9] [9]",
            "[9] [oct] [9]",
            "[9] [*9] [oct]",
            "[9] [9] [oct]",
            "[9] [*9] [*9]",
            "[9] [*9] [9]",
            "[9] [9] [*9]",
            "[9] [9] [9]",
        ];
        let expected_combinations = expected_raw_combinations
            .map(|raw| MicrowaveProgram::try_from(raw.to_string()).unwrap().program);
        let combinations = program_combinations(
            &MicrowaveProgram::try_from(RAW_TEST_PROGRAM.to_string())
                .unwrap()
                .program,
        );

        // 6 buttons: 1 empty sequence + 6 + 6^2 + 6^3
        assert_eq!(combinations.len(), 1 + 6 + 36 + 216);
        // shortest first, starting with "no buttons pushed"
        assert!(combinations[0].is_empty());
        assert!(combinations[1..7].iter().all(|c| c.len() == 1));
        assert!(combinations[7..43].iter().all(|c| c.len() == 2));
        assert!(combinations[43..].iter().all(|c| c.len() == 3));
        // no sequence is generated twice
        for (i, combination) in combinations.iter().enumerate() {
            assert!(!combinations[..i].contains(combination));
        }
        // the example methods of the puzzle are only some of the sequences
        for expected_combination in &expected_combinations {
            assert!(
                combinations.contains(expected_combination),
                "missing combination: {expected_combination:?}"
            );
        }
    }

    #[test]
    fn test_program_combinations_reachable_values() {
        let combinations = program_combinations(
            &MicrowaveProgram::try_from(RAW_TEST_PROGRAM.to_string())
                .unwrap()
                .program,
        );

        let mut values: Vec<MicrowaveProgramScalar> = combinations
            .into_iter()
            .map(|program| {
                MicrowaveProgram {
                    program_value: MicrowaveProgram::INITIAL_PROGRAM_VALUE,
                    program_counter: 0,
                    program,
                }
                .run()
                .unwrap()
            })
            .collect();
        values.sort_unstable();
        values.dedup();

        assert_eq!(
            values,
            vec![
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ]
        );
        assert_eq!(values.iter().sum::<MicrowaveProgramScalar>(), 4268);
    }
}
