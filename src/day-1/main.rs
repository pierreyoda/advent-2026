use std::collections::HashMap;

use advent_2026_common::{DayPuzzlePart, run_day_puzzle_solver};
use anyhow::{Context, Error, Result};

type ItemIdScalar = u32;

#[derive(Debug)]
struct Item {
    id: ItemIdScalar,
}

impl TryFrom<String> for Item {
    type Error = Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let id = value
            .parse::<u32>()
            .with_context(|| format!("ItemId cannot be parsed from string: {}", value))?;
        Ok(Item { id })
    }
}

fn items_ids_analysis(items_ids: &[ItemIdScalar], reversed: bool) -> usize {
    // count occurrences of each item ID
    let mut occurrences = HashMap::<ItemIdScalar, usize>::new();
    for item_id in items_ids {
        *occurrences.entry(*item_id).or_insert(0) += 1;
    }
    // sort by highest occurrences count
    let mut occurrences_vec: Vec<(ItemIdScalar, usize)> = occurrences.into_iter().collect();
    let comparison_function: fn(&(u32, usize), &(u32, usize)) -> std::cmp::Ordering = if reversed {
        |a: &(ItemIdScalar, usize), b: &(ItemIdScalar, usize)| a.1.cmp(&b.1)
    } else {
        |a: &(ItemIdScalar, usize), b: &(ItemIdScalar, usize)| b.1.cmp(&a.1)
    };
    occurrences_vec.sort_by(comparison_function);

    occurrences_vec
        .iter()
        .take(3)
        .fold(1, |value, id| value * id.0 as usize)
}

fn main() -> Result<()> {
    // Part 1
    run_day_puzzle_solver(1, DayPuzzlePart::One, b'\n', |input: Vec<Item>| {
        Ok(items_ids_analysis(
            &input.iter().map(|i| i.id).collect::<Vec<ItemIdScalar>>(),
            false,
        ))
    })?;

    // Part 2
    run_day_puzzle_solver(1, DayPuzzlePart::One, b'\n', |input: Vec<Item>| {
        Ok(items_ids_analysis(
            &input.iter().map(|i| i.id).collect::<Vec<ItemIdScalar>>(),
            true,
        ))
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::items_ids_analysis;

    fn get_test_items_ids() -> Vec<u32> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }

    #[test]
    fn test_part_1_ids_analysis() {
        assert_eq!(
            items_ids_analysis(&get_test_items_ids(), false),
            76 * 57 * 43
        );
    }

    #[test]
    fn test_part_2_ids_analysis() {
        assert_eq!(
            items_ids_analysis(&get_test_items_ids(), true),
            45 * 78 * 55
        );
    }
}
