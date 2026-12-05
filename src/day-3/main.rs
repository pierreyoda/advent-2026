use advent_2026_common::{DayPuzzlePart, run_day_puzzle_solver};
use anyhow::{Error, Result, anyhow};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum MapElement {
    Ground,
    Tree,
}

impl TryFrom<char> for MapElement {
    type Error = Error;

    fn try_from(value: char) -> Result<Self> {
        match value {
            '.' => Ok(MapElement::Ground),
            '#' => Ok(MapElement::Tree),
            _ => Err(anyhow!("Invalid MapElement character: {}", value)),
        }
    }
}

#[derive(Debug)]
struct MapCoordinates {
    x: usize,
    y: usize,
}

#[derive(Debug)]
struct Map {
    /// Flattened grid, row-first (row-major): all of row 0 left to right, then
    /// row 1, etc. The element at `(x, y)` is at index `y * width + x`.
    elements: Vec<MapElement>,
    width: usize,
    height: usize,
}

impl TryFrom<String> for Map {
    type Error = Error;

    fn try_from(value: String) -> Result<Self> {
        let lines: Vec<&str> = value.lines().map(|line| line.trim()).collect();
        if lines.is_empty() {
            return Err(anyhow!("A Map cannot be empty"));
        }
        let width = lines[0].len();
        let height = lines.len();
        let elements = lines
            .iter()
            .flat_map(|line| line.chars())
            .map(MapElement::try_from)
            .collect::<Result<Vec<_>>>()?;
        if elements.len() != width * height {
            return Err(anyhow!(
                "All rows of a Map must have the same length (expected {}, got {})",
                width,
                elements.len() / height
            ));
        }
        Ok(Map {
            elements,
            width,
            height,
        })
    }
}

impl Map {
    fn coordinates_to_index(&self, coordinates: &MapCoordinates) -> usize {
        coordinates.y * self.width + coordinates.x % self.width
    }

    fn is_tree_at(&self, coordinates: &MapCoordinates) -> bool {
        let index = self.coordinates_to_index(coordinates);
        self.elements[index] == MapElement::Tree
    }

    fn count_squares(&self) -> usize {
        let mut squares = 0;
        // for coordinates (r, c) in the map, we count as square if and only if these 4 cells are trees:
        // (r, c), (r, c+s)
        // (r + s, c), (r + s, c + s)
        for r in 0..self.height {
            for c in 0..self.width {
                // the square must fit in the map both horizontally and vertically
                let max_side = (self.width - c).min(self.height - r);
                for s in 1..max_side {
                    let top_left = MapCoordinates { x: c, y: r };
                    let top_right = MapCoordinates { x: c + s, y: r };
                    let bottom_left = MapCoordinates { x: c, y: r + s };
                    let bottom_right = MapCoordinates { x: c + s, y: r + s };
                    if [top_left, top_right, bottom_left, bottom_right]
                        .iter()
                        .all(|coords| self.is_tree_at(coords))
                    {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }

    /// Counts the squares whose four corners are trees, at any rotation
    /// (grid-aligned squares included).
    ///
    /// A square is described by one corner `(x, y)` and the edge leaving it,
    /// going `a` columns across and `b` rows down. The next edge is the same
    /// vector turned by 90 degrees, `(-b, a)`, which gives the four corners:
    ///
    /// ```text
    /// (x, y)          (x + a, y + b)
    /// (x - b, y + a)  (x + a - b, y + a + b)
    /// ```
    ///
    /// With `a >= 1` and `b >= 0`, each square is found from exactly one of its
    /// corners, so none is counted twice. `b == 0` is the grid-aligned case.
    fn count_squares_rotating(&self) -> usize {
        let mut squares = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                if !self.is_tree_at(&MapCoordinates { x, y }) {
                    continue;
                }
                // `x - b` must not go past the left edge
                for b in 0..=x {
                    // `x + a` must stay within the width, `y + a + b` within the height
                    for a in 1..self.width - x {
                        if y + a + b >= self.height {
                            break;
                        }
                        let other_corners = [
                            MapCoordinates { x: x + a, y: y + b },
                            MapCoordinates { x: x - b, y: y + a },
                            MapCoordinates {
                                x: x + a - b,
                                y: y + a + b,
                            },
                        ];
                        if other_corners.iter().all(|coords| self.is_tree_at(coords)) {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }
}

fn main() -> Result<()> {
    // Part 1
    run_day_puzzle_solver(3, DayPuzzlePart::One, b'\n', |input: Vec<String>| {
        let raw_map = input.join("\n");
        let map = Map::try_from(raw_map)?;
        Ok(map.count_squares())
    })?;

    // Part 2
    run_day_puzzle_solver(3, DayPuzzlePart::Two, b'\n', |input: Vec<String>| {
        let raw_map = input.join("\n");
        let map = Map::try_from(raw_map)?;
        Ok(map.count_squares_rotating())
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coordinates_to_index() {
        let map = Map {
            elements: vec![
                MapElement::Ground,
                MapElement::Tree,
                MapElement::Ground,
                MapElement::Tree,
                MapElement::Ground,
                MapElement::Tree,
            ],
            width: 3,
            height: 2,
        };

        let index_of = |x: usize, y: usize| map.coordinates_to_index(&MapCoordinates { x, y });

        // first row: the index is the column
        assert_eq!(index_of(0, 0), 0);
        assert_eq!(index_of(1, 0), 1);
        assert_eq!(index_of(2, 0), 2);

        // second row: offset by one full width
        assert_eq!(index_of(0, 1), 3);
        assert_eq!(index_of(1, 1), 4);
        assert_eq!(index_of(2, 1), 5);

        // every in-bounds cell gets its own index, in row-major order
        let indices: Vec<usize> = (0..map.height)
            .flat_map(|y| (0..map.width).map(move |x| (x, y)))
            .map(|(x, y)| index_of(x, y))
            .collect();
        assert_eq!(indices, (0..map.elements.len()).collect::<Vec<_>>());

        // the index points at the expected element
        assert_eq!(map.elements[index_of(1, 0)], MapElement::Tree);
        assert_eq!(map.elements[index_of(0, 1)], MapElement::Tree);
        assert_eq!(map.elements[index_of(1, 1)], MapElement::Ground);

        // an out-of-bounds column wraps around within the same row
        assert_eq!(index_of(3, 0), 0);
        assert_eq!(index_of(4, 0), 1);
        assert_eq!(index_of(3, 1), 3); // wraps around to the first column
        assert_eq!(index_of(4, 1), 4);
        assert_eq!(index_of(5, 1), 5);
        assert_eq!(index_of(6, 1), 3); // wraps around to the first column again
    }

    #[test]
    fn test_map_parsing() {
        let map_str = r#"
            ..##.......
            #...#...#..
            .#....#..#.
            ..#.#...#.#
            .#...##..#.
            ..#.##.....
            .#.#.#....#
            .#........#
            #.##...#...
            #...##....#
            .#..#...#.#
        "#;
        // the raw string starts and ends with a blank line: trim them away
        let map = Map::try_from(map_str.trim().to_string()).unwrap();
        assert_eq!(map.width, 11);
        assert_eq!(map.height, 11);
        assert_eq!(map.elements.len(), 11 * 11);

        // rows are stored one after the other, in the order of the input
        let rendered_rows: Vec<String> = map
            .elements
            .chunks(map.width)
            .map(|row| {
                row.iter()
                    .map(|element| match element {
                        MapElement::Ground => '.',
                        MapElement::Tree => '#',
                    })
                    .collect()
            })
            .collect();
        let expected_rows: Vec<&str> = map_str.trim().lines().map(str::trim).collect();
        assert_eq!(rendered_rows, expected_rows);

        let trees_count = map
            .elements
            .iter()
            .filter(|&&element| element == MapElement::Tree)
            .count();
        assert_eq!(trees_count, 37);

        // spot checks: x is the column, y is the row
        let element_at =
            |x: usize, y: usize| map.elements[map.coordinates_to_index(&MapCoordinates { x, y })];
        assert_eq!(element_at(0, 0), MapElement::Ground);
        assert_eq!(element_at(2, 0), MapElement::Tree);
        assert_eq!(element_at(0, 1), MapElement::Tree);
        assert_eq!(element_at(1, 1), MapElement::Ground);
        assert_eq!(element_at(10, 3), MapElement::Tree);
        assert_eq!(element_at(9, 10), MapElement::Ground);
        assert_eq!(element_at(10, 10), MapElement::Tree);
    }

    #[test]
    fn test_map_parsing_errors() {
        // empty map
        assert!(Map::try_from(String::new()).is_err());
        // unknown character
        assert!(Map::try_from("..#\n.x.".to_string()).is_err());
        // rows of different lengths
        assert!(Map::try_from("..#\n.#".to_string()).is_err());
    }

    #[test]
    fn test_map_count_squares() {
        let map_str = r#"
            #...#
            .....
            .....
            .....
            #...#
        "#;
        let map = Map::try_from(map_str.trim().to_string()).unwrap();
        assert_eq!(map.count_squares(), 1);
    }

    #[test]
    fn test_map_count_squares_examples() {
        let count_squares = |rows: &[&str]| Map::try_from(rows.join("\n")).unwrap().count_squares();

        // one square
        assert_eq!(
            count_squares(&[".#..#", ".....", ".....", ".#..#", "....."]),
            1
        );
        assert_eq!(
            count_squares(&[".....", ".....", ".##..", ".##..", "....."]),
            1
        );
        assert_eq!(
            count_squares(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]),
            1
        );

        // two squares
        assert_eq!(count_squares(&["#..#", ".##.", ".##.", "#..#"]), 2);
        assert_eq!(
            count_squares(&["#...#", ".....", "..#.#", ".....", "#.#.#"]),
            2
        );
        assert_eq!(
            count_squares(&[
                "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
            ]),
            2
        );
        assert_eq!(
            count_squares(&[".##..", ".##.#", ".....", "#.##.", "..##."]),
            2
        );

        // four small squares and a large one
        assert_eq!(
            count_squares(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"]),
            5
        );

        // full map
        assert_eq!(
            count_squares(&["#####", "#####", "#####", "#####", "#####"]),
            30
        );
    }

    #[test]
    fn test_map_count_squares_non_square_maps() {
        let count_squares = |rows: &[&str]| Map::try_from(rows.join("\n")).unwrap().count_squares();

        // wider than tall: a square must not wrap around the right edge
        assert_eq!(count_squares(&["##.##", "##.##"]), 2);
        // taller than wide
        assert_eq!(count_squares(&["##", "##", ".#", "##", "##"]), 2);
        // a single row or column cannot hold any square
        assert_eq!(count_squares(&["#####"]), 0);
        assert_eq!(count_squares(&["#", "#", "#"]), 0);

        // example from the problem description: 2 squares
        assert_eq!(count_squares(&["#..#", ".##.", ".##.", "#..#"]), 2);
        assert_eq!(
            Map::try_from(
                r#"
                    #...#..
                    .......
                    ..#...#
                    .......
                    #...#..
                    .......
                    ..#...#
                "#
                .trim()
                .to_string()
            )
            .unwrap()
            .count_squares(),
            2
        );
        // example from the problem description: 5 squares
        assert_eq!(
            Map::try_from(
                r#"
                    #.#.#
                    .....
                    #.#.#
                    .....
                    #.#.#
                "#
                .trim()
                .to_string()
            )
            .unwrap()
            .count_squares(),
            5
        );
        // example from the problem description: 30 squares
        assert_eq!(
            Map::try_from(
                r#"
                    #####
                    #####
                    #####
                    #####
                    #####
                "#
                .trim()
                .to_string()
            )
            .unwrap()
            .count_squares(),
            30
        );
    }

    #[test]
    fn test_map_count_squares_rotating() {
        let expected_squares: [(&str, usize); 8] = [
            (
                r#"
                    #...#
                    .....
                    .....
                    .....
                    #...#
                "#,
                1,
            ),
            (
                r#"
                    .#...
                    ....#
                    .....
                    #....
                    ...#.
                "#,
                1,
            ),
            (
                r#"
                    ..#..
                    .....
                    #...#
                    .....
                    ..#..
                "#,
                1,
            ),
            (
                r#"
                    ....#..
                    .......
                    #......
                    .......
                    ......#
                    .......
                    ..#....
                "#,
                1,
            ),
            (
                r#"
                    #..#..#
                    .......
                    .......
                    #..#..#
                    .......
                    .......
                    #..#..#
                "#,
                6,
            ),
            (
                r#"
                    ..#....
                    ....#..
                    .#....#
                    ...#...
                    #....#.
                    ..#....
                    ....#..
                "#,
                6,
            ),
            (
                r#"
                    #.###
                    .##.#
                    ##.##
                    .#.#.
                    .##.#
                "#,
                5,
            ),
            (
                r#"
                    #######
                    #######
                    #######
                    #######
                    #######
                    #######
                    #######
                "#,
                196,
            ),
        ];

        for (map_str, expected_count) in expected_squares {
            let map = Map::try_from(map_str.trim().to_string()).unwrap();
            let actual_count = map.count_squares_rotating();
            assert_eq!(
                actual_count, expected_count,
                "squares counted={} instead of {} for map: {:?}",
                actual_count, expected_count, map
            );
        }
    }
}
