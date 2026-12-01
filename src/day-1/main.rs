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

fn items_ids_analysis(items_ids: &[ItemIdScalar]) -> usize {
    // count occurrences of each item ID
    let mut occurrences = HashMap::<ItemIdScalar, usize>::new();
    for item_id in items_ids {
        *occurrences.entry(*item_id).or_insert(0) += 1;
    }
    // sort by highest occurrences count
    let mut occurrences_vec: Vec<(ItemIdScalar, usize)> = occurrences.into_iter().collect();
    occurrences_vec.sort_by(|a, b| b.1.cmp(&a.1));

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
        ))
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::items_ids_analysis;

    #[test]
    fn test_day1_ids_analysis() {
        let items_ids = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        assert_eq!(items_ids_analysis(&items_ids), 76 * 57 * 43);
    }
}
