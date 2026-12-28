use aoc_2026::common::{ParseError, Parseable};
use clap::Parser;
use std::{error::Error, path::Path};

/// Advent of code 2026 day 1 solution
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// The name of the file to open
    #[arg(default_value = "input/day03/input.txt")]
    file: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let result = parse_and_execute(args.file)?;
    println!("Result: {result}");
    Ok(())
}

/// Space for a tree or ground
///
/// Represented as i64 so that the cast to i64 is guaranteed to not have side effects
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Plot {
    Tree,
    Ground,
}

impl TryFrom<char> for Plot {
    type Error = ParseError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Tree),
            '.' => Ok(Self::Ground),
            c => Err(ParseError::new(c.to_string())),
        }
    }
}

/// Newtype for [Vec] of [Plot]
#[derive(Debug, PartialEq, Eq, Clone)]
struct PlotRow(Vec<Plot>);

impl TryFrom<String> for PlotRow {
    type Error = ParseError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value
            .chars()
            .map(Plot::try_from)
            .collect::<Result<Vec<Plot>, _>>()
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
    // Parse the input, then map it to a 2D Vec
    let plots: Vec<Vec<Plot>> = Vec::<PlotRow>::parse(filename)?
        .into_iter()
        .map(|p: PlotRow| p.0)
        .collect();

    Ok(plots
        .iter()
        .enumerate()
        // Flat map into a tuple of (row_index, col_index) for each element in the 2d Vec
        // Potential improvement if needed for performance: only map the plots where there is a tree
        .flat_map(|(row_index, row)| (0..row.len()).map(move |col_index| (row_index, col_index)))
        // Count the squares of each element
        .map(|(row, col)| count_squares(row, col, &plots))
        .reduce(i64::saturating_add)
        .unwrap_or_default())
}

/// Count the squares formed with the `row_index`, `col_index` in the upper left corner
///
/// returns 0 when the plot at `row_index`, `col_index` doesn't exist or is not [`Plot::Tree`]
fn count_squares(row_index: usize, col_index: usize, plots: &[Vec<Plot>]) -> i64 {
    if let Some(plot) = plots.get(row_index).and_then(|row| row.get(col_index))
        && *plot == Plot::Tree
    {
        todo!()
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(feature = "part2"))]
    mod part1_tests {
        use super::*;
        use std::assert_matches;

        #[test]
        fn test_parse_and_execute_1_1() {
            assert_matches!(parse_and_execute("input/day03/test-input-1-1.txt"), Ok(1));
        }

        #[test]
        fn test_parse_and_execute_1_2() {
            assert_matches!(parse_and_execute("input/day03/test-input-1-2.txt"), Ok(1));
        }

        #[test]
        fn test_parse_and_execute_1_3() {
            assert_matches!(parse_and_execute("input/day03/test-input-1-3.txt"), Ok(1));
        }

        #[test]
        fn test_parse_and_execute_1_4() {
            assert_matches!(parse_and_execute("input/day03/test-input-1-4.txt"), Ok(1));
        }

        #[test]
        fn test_parse_and_execute_2_1() {
            assert_matches!(parse_and_execute("input/day03/test-input-2-1.txt"), Ok(2));
        }

        #[test]
        fn test_parse_and_execute_2_2() {
            assert_matches!(parse_and_execute("input/day03/test-input-2-2.txt"), Ok(2));
        }

        #[test]
        fn test_parse_and_execute_2_3() {
            assert_matches!(parse_and_execute("input/day03/test-input-2-3.txt"), Ok(2));
        }

        #[test]
        fn test_parse_and_execute_5() {
            assert_matches!(parse_and_execute("input/day03/test-input-5.txt"), Ok(5));
        }

        #[test]
        fn test_parse_and_execute_30() {
            assert_matches!(parse_and_execute("input/day03/test-input-30.txt"), Ok(30));
        }
    }

    #[cfg(feature = "part2")]
    mod part2_tests {
        use super::*;
    }
}
