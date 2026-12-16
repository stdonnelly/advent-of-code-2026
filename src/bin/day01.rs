use aoc_2026::common::Parseable;
use clap::Parser;
use std::{collections::HashMap, error::Error, path::Path};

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

impl TryFrom<String> for Container {
    type Error = std::io::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value
            .parse()
            .map(Container)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
    }
}

/// Parse the input file and get the solution
///
/// # Errors
///
/// An error will be thrown if there are any issues with parsing or executing the code.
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
    let mut top_values = [(Container(-1), -1i64); 3];
    for container_count in container_counts {
        let count = &container_count.1;
        if *count > top_values[0].1 {
            top_values[0] = container_count;
            // Cascade to keep the array ordered
            if top_values[0].1 > top_values[1].1 {
                top_values.swap(0, 1);
                if top_values[1].1 > top_values[2].1 {
                    top_values.swap(1, 2);
                }
            }
        }
    }

    Ok(top_values[0]
        .0
        .0
        .saturating_mul(top_values[1].0.0)
        .saturating_mul(top_values[2].0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn test_parse_and_execute() {
        assert_matches!(parse_and_execute("input/day01/test-input.txt"), Ok(186_276));
    }
}
