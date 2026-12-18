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
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = std::io::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value.into() {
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
#[cfg(not(feature = "part2"))]
fn parse_and_execute<P: AsRef<Path>>(filename: P) -> Result<i64, Box<dyn Error>> {
    // Parse the input
    let waypoints: WaypointList = <Vec<WaypointList> as Parseable<_>>::parse(filename)?
        .into_iter()
        .next()
        .ok_or_else(|| ParseError("Unable to parse the file because it is empty".to_owned()))?;

    Ok(travel_waypoints(&waypoints))
}

#[cfg(not(feature = "part2"))]
fn travel_waypoints(waypoints: &WaypointList) -> i64 {
    todo!();
}

/// Parse the input file and get the solution
///
/// # Errors
///
/// An error will be thrown if there are any issues with parsing or executing the code.
#[cfg(feature = "part2")]
fn parse_and_execute<P: AsRef<Path>>(filename: P) -> Result<i64, Box<dyn Error>> {
    todo!();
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
            assert_eq!(travel_waypoints(waypoints), 11);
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
            assert_eq!(travel_waypoints(waypoints), 30);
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
            assert_eq!(travel_waypoints(waypoints), 35);
        }
    }

    #[cfg(feature = "part2")]
    mod part2_tests {

        #[test]
        #[ignore = "Part 2 not started yet"]
        fn test_parse_and_execute() {
            assert_matches!(parse_and_execute("input/day02/test-input.txt"), Ok(-1));
        }
    }
}
