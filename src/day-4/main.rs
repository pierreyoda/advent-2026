use advent_2026_common::{DayPuzzlePart, run_day_puzzle_solver};
use anyhow::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BarcodeColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<char> for BarcodeColor {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self> {
        match value {
            'r' => Ok(BarcodeColor::Red),
            'o' => Ok(BarcodeColor::Orange),
            'y' => Ok(BarcodeColor::Yellow),
            'g' => Ok(BarcodeColor::Green),
            'b' => Ok(BarcodeColor::Blue),
            'v' => Ok(BarcodeColor::Violet),
            '?' => Ok(BarcodeColor::Unknown),
            _ => Err(anyhow::anyhow!("Invalid BarcodeColor character: {}", value)),
        }
    }
}

#[derive(Debug)]
struct Barcode {
    colors: Vec<BarcodeColor>,
}

impl TryFrom<String> for Barcode {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self> {
        let colors = value
            .chars()
            .map(BarcodeColor::try_from)
            .collect::<Result<Vec<_>>>()?;
        if colors.is_empty() {
            return Err(anyhow::anyhow!("A Barcode cannot be empty"));
        }
        Ok(Barcode { colors })
    }
}

impl Barcode {
    fn minimal_instructions_count(&self) -> usize {
        // brute force: the first feasible length is the answer,
        // and the barcode's own length is always feasible
        (1..=self.colors.len())
            .find(|&length| self.is_instructions_length_feasible(length))
            .expect("a Barcode is never empty")
    }

    /// Can some list of `length` instructions reproduce every known color?
    ///
    /// Positions `slot`, `slot + length`, `slot + 2 * length`... are all printed
    /// by the same instruction, so their known colors must all agree.
    fn is_instructions_length_feasible(&self, length: usize) -> bool {
        (0..length).all(|slot| {
            let mut known_colors = self
                .colors
                .iter()
                .skip(slot)
                .step_by(length)
                .filter(|&&color| color != BarcodeColor::Unknown);
            match known_colors.next() {
                Some(required) => known_colors.all(|color| color == required),
                None => true,
            }
        })
    }
}

fn main() -> Result<()> {
    // Part 1
    run_day_puzzle_solver(4, DayPuzzlePart::One, b'\n', |input: Vec<Barcode>| {
        Ok(input
            .iter()
            .map(Barcode::minimal_instructions_count)
            .sum::<usize>())
    })?;

    // Part 2
    run_day_puzzle_solver(4, DayPuzzlePart::Two, b'\n', |input: Vec<String>| {
        let raw = input.join("");
        let barcode = Barcode::try_from(raw)?;
        Ok(barcode.minimal_instructions_count())
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{Barcode, BarcodeColor};

    #[test]
    fn test_barcode_parsing() {
        assert_eq!(
            Barcode::try_from("roygbv".to_string()).unwrap().colors,
            vec![
                BarcodeColor::Red,
                BarcodeColor::Orange,
                BarcodeColor::Yellow,
                BarcodeColor::Green,
                BarcodeColor::Blue,
                BarcodeColor::Violet,
            ]
        );
        assert_eq!(
            Barcode::try_from("?rv".to_string()).unwrap().colors,
            vec![
                BarcodeColor::Unknown,
                BarcodeColor::Red,
                BarcodeColor::Violet,
            ]
        );
    }

    #[test]
    fn test_minimal_instructions_count() {
        let pairs: Vec<(&str, usize)> = vec![
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (raw_barcode, expected) in pairs {
            let barcode = Barcode::try_from(raw_barcode.to_string()).unwrap();
            assert_eq!(barcode.minimal_instructions_count(), expected);
        }
    }
}
