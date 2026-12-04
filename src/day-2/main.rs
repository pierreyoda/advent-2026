use advent_2026_common::{DayPuzzlePart, run_day_puzzle_solver};
use anyhow::Result;

pub type RobotDistanceScalar = usize;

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

const POSSIBLE_WAYPOINT_COLORS: [WaypointColor; 6] = [
    WaypointColor::Red,
    WaypointColor::Orange,
    WaypointColor::Yellow,
    WaypointColor::Green,
    WaypointColor::Blue,
    WaypointColor::Violet,
];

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
    /// Compute the total distance the robot travels to complete its program.
    ///
    /// The waypoints repeat forever, so only the current color matters:
    /// the next waypoint of a given color is always 1 to 6 steps ahead.
    fn travel_distance(&self) -> RobotDistanceScalar {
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

    /// Compute the optimized program that maximizes the distance traveled by the robot, as well as the corresponding distance traveled.
    fn optimized_program(&self) -> (Vec<WaypointColor>, RobotDistanceScalar) {
        let mut optimized_program = Vec::with_capacity(self.program.len());
        let mut total_distance = 0;

        // only the instructions of the existing program can be rearranged
        let mut remaining = [0usize; WaypointColor::COUNT];
        for &color in &self.program {
            remaining[color.index()] += 1;
        }

        let mut current = WaypointColor::Red;
        for _ in 0..self.program.len() {
            // each remaining color gives a distinct step in 1..=6, so there are no ties
            let (best_color, best_step) = POSSIBLE_WAYPOINT_COLORS
                .into_iter()
                .filter(|color| remaining[color.index()] > 0)
                .map(|color| {
                    let step = (color.index() + WaypointColor::COUNT - current.index())
                        % WaypointColor::COUNT;
                    (
                        color,
                        if step == 0 {
                            WaypointColor::COUNT
                        } else {
                            step
                        },
                    )
                })
                .max_by_key(|&(_, step)| step)
                .expect("an instruction remains for each iteration");

            remaining[best_color.index()] -= 1;
            optimized_program.push(best_color);
            total_distance += best_step;
            current = best_color;
        }

        (optimized_program, total_distance)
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

    // Part 2
    run_day_puzzle_solver(2, DayPuzzlePart::Two, b'\n', |input: Vec<Robot>| {
        let robot = input
            .first()
            .ok_or_else(|| anyhow::anyhow!("Missing robot program in input"))?;
        Ok(robot.optimized_program().1)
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

    #[test]
    fn test_robot_optimized_program() {
        assert_eq!(
            robot_with_program("vrvbvg").optimized_program(),
            (robot_with_program("rvvvbg").program, 33)
        );
        assert_eq!(robot_with_program("groovyyoyo").optimized_program().1, 55);
        assert_eq!(
            robot_with_program("roygbvroygbvroygbv")
                .optimized_program()
                .1,
            103
        );
    }
}
