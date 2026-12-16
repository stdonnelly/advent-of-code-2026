use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

/// Trait for objects that can be parsed from a filename
///
/// Implemented for [`Vec<T: TryFrom<String>>`].
pub trait Parseable<P: AsRef<Path>>: Sized {
    type Error;

    /// Parses a file into Self
    ///
    /// # Errors
    ///
    /// Will return `Err` if the file cannot be parsed due to an IO Error or a parse error.
    fn parse(filename: P) -> Result<Self, Self::Error>;
}

impl<T, P> Parseable<P> for Vec<T>
where
    T: TryFrom<String>,
    P: AsRef<Path>,
    std::io::Error: From<T::Error>,
{
    type Error = std::io::Error;

    fn parse(filename: P) -> Result<Self, Self::Error> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);

        // Several things are in the map closure:
        // 1. Use the ? operator to get a `String` from the line
        // 2. Try to parse the string using try_from
        // 3. Use the ? operator on that result to consolidate that error
        // 4. Wrap it in an `Ok(...)` for the return values
        // 5. Use the collect() instance function to collect the `Iterator<Result<_,_>>` into `Result<Vec<_>,_>`
        reader.lines().map(|line| Ok(T::try_from(line?)?)).collect()
    }
}
