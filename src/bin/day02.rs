use aoc_2026::common::Parseable;
use clap::Parser;
use std::{error::Error, fmt::Display, io::ErrorKind::InvalidData, path::Path};

/// Advent of code 2026 day 1 solution
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// The name of the file to open
    #[arg(default_value = "input/day02/input.txt")]
    file: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let result = parse_and_execute(args.file)?;
    println!("Result: {result}");
    Ok(())
}

/// Error encountered while parsing
#[derive(Debug)]
struct ParseError(String);

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Parse error: {}", self.0)
    }
}

impl Error for ParseError {}

/// Waypoint for the robot, can be anyone of the 6 colors
///
/// Represented as i64 so that the cast to i64 is guaranteed to not have side effects
#[repr(i64)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl TryFrom<char> for Waypoint {
    type Error = std::io::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            c => Err(std::io::Error::new(
                InvalidData,
                ParseError(format!("Unable to parse character '{c}'")),
            )),
        }
    }
}

impl From<Waypoint> for i64 {
    // Allow as conversions here because this is a safe conversion
    #[allow(clippy::as_conversions)]
    fn from(value: Waypoint) -> Self {
        value as Self
    }
}

/// Newtype for [Vec] of [Waypoint]
#[derive(Debug, PartialEq, Eq, Clone)]
struct WaypointList(Vec<Waypoint>);

impl TryFrom<String> for WaypointList {
    type Error = std::io::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value
            .chars()
            .map(Waypoint::try_from)
            .collect::<Result<Vec<Waypoint>, _>>()
            .map(Self)
    }
}

/// Parse the input file and get the solution
///
/// # Errors
///
/// An error will be thrown if there are any issues with parsing or executing the code.
fn parse_and_execute<P: AsRef<Path>>(filename: P) -> Result<i64, Box<dyn Error>> {
    // Parse the input
    let waypoints: WaypointList = <Vec<WaypointList> as Parseable<_>>::parse(filename)?
        .into_iter()
        .next()
        .ok_or_else(|| ParseError("Unable to parse the file because it is empty".to_owned()))?;

    Ok(travel_waypoints(&waypoints))
}

/// Travel between the waypoints and determine how many moves are needed
#[cfg(not(feature = "part2"))]
fn travel_waypoints(waypoints: &WaypointList) -> i64 {
    // Counter to count the number of moves
    let mut count: i64 = 0;
    // Current waypoint
    let mut state = &Waypoint::Red;

    for waypoint in &waypoints.0 {
        // Get the difference
        let this_count: i64 = Into::<i64>::into(*waypoint).wrapping_sub((*state).into());

        // If the difference is "negative", wrap around.
        // Otherwise, just use the count itself
        count = count.saturating_add(if this_count <= 0 {
            this_count.wrapping_add(6)
        } else {
            this_count
        });

        // Finally, reset the state
        state = waypoint;
    }

    count
}

/// Travel between the waypoints and determine how many moves are needed
///
/// This one rearranges the waypoints to find the furthest distance possible
#[cfg(feature = "part2")]
fn travel_waypoints(waypoints: &WaypointList) -> i64 {
    todo!();

    // 1. Count all the instances of each color.
    // This will help because the farthest color is always the current color.

    // 2. Order the colors in the longest order:
    //   a. All reds are first
    //   b. All violets
    //   c. All of each color going backwards in order until orange
    //
    // This is not necessary beacuse math can be used to determine the pattern without organizing.
    // Take the number of steps time 6 (the number of steps between same color), then minus some number (possibly the number of colors present?)
    // The number Red - (next lowest color found) + 6. For example, if orange is present, subtract 5. If only red and violet are present, subtract 1.

}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(feature = "part2"))]
    mod part1_tests {
        use super::*;
        use std::assert_matches;

        #[test]
        fn test_parse_and_execute() {
            assert_matches!(parse_and_execute("input/day02/test-input.txt"), Ok(16));
        }

        #[test]
        fn test_travel_waypoints_roygbv() {
            let waypoints = WaypointList(vec![
                Waypoint::Red,
                Waypoint::Orange,
                Waypoint::Yellow,
                Waypoint::Green,
                Waypoint::Blue,
                Waypoint::Violet,
            ]);
            assert_eq!(travel_waypoints(&waypoints), 11);
        }

        #[test]
        fn test_travel_waypoints_vbgyor() {
            let waypoints = WaypointList(vec![
                Waypoint::Violet,
                Waypoint::Blue,
                Waypoint::Green,
                Waypoint::Yellow,
                Waypoint::Orange,
                Waypoint::Red,
            ]);
            assert_eq!(travel_waypoints(&waypoints), 30);
        }
        #[test]
        fn test_travel_waypoints_vvvvvv() {
            let waypoints = WaypointList(vec![
                Waypoint::Violet,
                Waypoint::Violet,
                Waypoint::Violet,
                Waypoint::Violet,
                Waypoint::Violet,
                Waypoint::Violet,
            ]);
            assert_eq!(travel_waypoints(&waypoints), 35);
        }
    }

    #[cfg(feature = "part2")]
    mod part2_tests {
        use super::*;

        #[test]
        fn test_travel_waypoints_rybryb() {
            let waypoints = WaypointList(vec![
                Waypoint::Red,
                Waypoint::Yellow,
                Waypoint::Blue,
                Waypoint::Red,
                Waypoint::Yellow,
                Waypoint::Blue,
            ]);
            assert_eq!(travel_waypoints(&waypoints), 32);
        }

        #[test]
        fn test_travel_waypoints_vrvbvg() {
            let waypoints = WaypointList(vec![
                Waypoint::Violet,
                Waypoint::Red,
                Waypoint::Violet,
                Waypoint::Blue,
                Waypoint::Violet,
                Waypoint::Green,
            ]);
            assert_eq!(travel_waypoints(&waypoints), 55);
        }

        #[test]
        fn test_travel_waypoints_groovyyoyo() {
            let waypoints = WaypointList(vec![
                Waypoint::Green,
                Waypoint::Red,
                Waypoint::Orange,
                Waypoint::Orange,
                Waypoint::Violet,
                Waypoint::Yellow,
                Waypoint::Yellow,
                Waypoint::Orange,
                Waypoint::Yellow,
                Waypoint::Orange,
            ]);
            assert_eq!(travel_waypoints(&waypoints), 103);
        }
    }
}
