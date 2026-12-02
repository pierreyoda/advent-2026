use advent_2026_common::{DayPuzzlePart, run_day_puzzle_solver};
use anyhow::Result;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for WaypointColor {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self> {
        match value {
            'r' => Ok(WaypointColor::Red),
            'o' => Ok(WaypointColor::Orange),
            'y' => Ok(WaypointColor::Yellow),
            'g' => Ok(WaypointColor::Green),
            'b' => Ok(WaypointColor::Blue),
            'v' => Ok(WaypointColor::Violet),
            _ => Err(anyhow::anyhow!(
                "Invalid WaypointColor character: {}",
                value
            )),
        }
    }
}

impl WaypointColor {
    /// Number of colors in the repeating waypoints pattern.
    const COUNT: usize = 6;

    /// Index of the color in the repeating `roygbv` pattern.
    fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug)]
struct Robot {
    program: Vec<WaypointColor>,
}

impl TryFrom<String> for Robot {
    type Error = anyhow::Error;

    fn try_from(value: String) -> Result<Self> {
        let program = value
            .chars()
            .map(WaypointColor::try_from)
            .collect::<Result<Vec<_>>>()?;
        if program.is_empty() {
            return Err(anyhow::anyhow!("A robot program cannot be empty"));
        }
        Ok(Robot { program })
    }
}

impl Robot {
    /// Get the total distance the robot travels to complete its program.
    ///
    /// The waypoints repeat forever, so only the current color matters:
    /// the next waypoint of a given color is always 1 to 6 steps ahead.
    fn travel_distance(&self) -> usize {
        let mut total_distance = 0;

        // The robot starts at a red waypoint.
        let mut current = WaypointColor::Red;
        for &color in &self.program {
            let step =
                (color.index() + WaypointColor::COUNT - current.index()) % WaypointColor::COUNT;
            // Same color: the robot goes a full cycle to the *next* one.
            total_distance += if step == 0 {
                WaypointColor::COUNT
            } else {
                step
            };
            current = color;
        }

        total_distance
    }
}

fn main() -> Result<()> {
    // Part 1
    run_day_puzzle_solver(2, DayPuzzlePart::One, b'\n', |input: Vec<Robot>| {
        let robot = input
            .first()
            .ok_or_else(|| anyhow::anyhow!("Missing robot program in input"))?;
        Ok(robot.travel_distance())
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::Robot;

    fn robot_with_program(program: &str) -> Robot {
        Robot::try_from(program.to_string()).unwrap()
    }

    #[test]
    fn test_robot_travel_distances() {
        assert_eq!(robot_with_program("obbvb").travel_distance(), 16);
        assert_eq!(robot_with_program("roygbv").travel_distance(), 11);
        assert_eq!(robot_with_program("vbgyor").travel_distance(), 30);
        assert_eq!(robot_with_program("vvvvvv").travel_distance(), 35);
    }
}
