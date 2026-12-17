use aoc_2026::common::Parseable;
use clap::Parser;
use std::{collections::HashMap, error::Error, fmt, path::Path};

/// Advent of code 2026 day 1 solution
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// The name of the file to open
    #[arg(default_value = "input/day01/input.txt")]
    file: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let result = parse_and_execute(args.file)?;
    println!("Result: {result}");
    Ok(())
}

/// Newtype for a container ID, which is just a number
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
struct Container(i64);

#[derive(Debug, Clone)]
struct ArrayIndexOutOfBounds {
    attempted_index: usize,
}

impl fmt::Display for ArrayIndexOutOfBounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Index {} out of bounds for array", self.attempted_index)
    }
}

impl Error for ArrayIndexOutOfBounds {}

impl TryFrom<String> for Container {
    type Error = std::io::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value
            .parse()
            .map(Container)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
    }
}

const CONTAINER_COUNT: usize = 3;

/// Parse the input file and get the solution
///
/// # Errors
///
/// An error will be thrown if there are any issues with parsing or executing the code.
#[cfg(not(feature = "part2"))]
fn parse_and_execute<P: AsRef<Path>>(filename: P) -> Result<i64, Box<dyn Error>> {
    // Parse the input
    let input: Vec<Container> = Parseable::parse(filename)?;

    // Create a map that includes every container ID and counts how many times that container was seen
    let mut container_counts: HashMap<Container, i64> = HashMap::new();
    for container in input {
        let container_count = container_counts.entry(container).or_insert(0);
        *container_count = container_count.saturating_add(1);
    }

    // Find the top values
    // Special case: if there are fewer than
    if container_counts.len() <= CONTAINER_COUNT {
        return Ok(container_counts
            .into_keys()
            .map(|Container(id)| id)
            .reduce(i64::saturating_mul)
            .unwrap_or_default());
    }
    let mut top_values = [(Container(-1), i64::MIN); CONTAINER_COUNT];
    for container_count in container_counts {
        let count = &container_count.1;

        if *count > top_values[0].1 {
            top_values[0] = container_count;
            // Cascade to keep the array ordered
            for i in 0..(CONTAINER_COUNT - 1) {
                let next = i.saturating_add(1);
                if top_values
                    .get(i)
                    .ok_or(ArrayIndexOutOfBounds { attempted_index: i })?
                    .1
                    > top_values
                        .get(next)
                        .ok_or(ArrayIndexOutOfBounds {
                            attempted_index: next,
                        })?
                        .1
                {
                    top_values.swap(i, next);
                }
            }
        }
    }

    Ok(top_values
        .iter()
        .map(|(Container(id), _)| *id)
        .reduce(i64::saturating_mul)
        .unwrap_or_default())
}

/// Parse the input file and get the solution
///
/// # Errors
///
/// An error will be thrown if there are any issues with parsing or executing the code.
#[cfg(feature = "part2")]
fn parse_and_execute<P: AsRef<Path>>(filename: P) -> Result<i64, Box<dyn Error>> {
    // Parse the input
    let input: Vec<Container> = Parseable::parse(filename)?;

    // Create a map that includes every container ID and counts how many times that container was seen
    let mut container_counts: HashMap<Container, i64> = HashMap::new();
    for container in input {
        let container_count = container_counts.entry(container).or_insert(0);
        *container_count = container_count.saturating_add(1);
    }

    // Find the top values
    // Special case: if there are fewer than
    if container_counts.len() <= CONTAINER_COUNT {
        return Ok(container_counts
            .into_keys()
            .map(|Container(id)| id)
            .reduce(i64::saturating_mul)
            .unwrap_or_default());
    }
    let mut top_values = [(Container(-1), i64::MAX); CONTAINER_COUNT];
    for container_count in container_counts {
        let count = &container_count.1;

        if *count < top_values[0].1 {
            top_values[0] = container_count;
            // Cascade to keep the array ordered
            for i in 0..(CONTAINER_COUNT - 1) {
                let next = i.saturating_add(1);
                if top_values
                    .get(i)
                    .ok_or(ArrayIndexOutOfBounds { attempted_index: i })?
                    .1
                    < top_values
                        .get(next)
                        .ok_or(ArrayIndexOutOfBounds {
                            attempted_index: next,
                        })?
                        .1
                {
                    top_values.swap(i, next);
                }
            }
        }
    }

    Ok(top_values
        .iter()
        .map(|(Container(id), _)| *id)
        .reduce(i64::saturating_mul)
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[cfg(not(feature = "part2"))]
    #[test]
    fn test_parse_and_execute() {
        assert_matches!(parse_and_execute("input/day01/test-input.txt"), Ok(186_276));
    }
    #[cfg(feature = "part2")]
    #[test]
    fn test_parse_and_execute() {
        assert_matches!(parse_and_execute("input/day01/test-input.txt"), Ok(193_050));
    }
}
