use std::{
    error::Error,
    fmt::Display,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

/// Trait for objects that can be parsed from a filename
///
/// Implemented for [`Vec<T: TryFrom<String>>`], where the [`TryFrom::Error`] can be converted to [`std::io::Error`] with [From].
/// One way to do this is to use the error type [`ParseError`]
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

/// Error to be thrown by [`Parseable::parse`] and the `try_from()`
///
/// Use the [`ParseError::new`] or [`ParseError::with_source`] method to construct.
#[derive(Debug)]
pub struct ParseError {
    /// The item that was not able to be parsed
    unparsed: String,
    /// The source, if relevant
    source: Option<Box<dyn Error + Send + Sync + 'static>>,
}

impl ParseError {
    /// Constructor without a "source"
    ///
    /// `unparsed` is the character or String that was not able to be parsed
    #[must_use = "Constructor"]
    pub fn new(unparsed: String) -> Self {
        Self {
            unparsed,
            source: Option::None,
        }
    }

    /// Constructor with "source"
    ///
    /// `unparsed` is the character or String that was not able to be parsed.
    /// `source` is the error that caused this error.
    #[must_use = "Constructor"]
    pub fn with_source<E: Error + Send + Sync + 'static>(unparsed: String, source: E) -> Self {
        Self {
            unparsed,
            source: Option::Some(Box::new(source)),
        }
    }
}

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Parse error: Unable to parse '{}'", self.unparsed)
    }
}

impl Error for ParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // As conversions have been allowed because this is the only way to convert this to remove the Send and Sync traits.
        #[allow(clippy::as_conversions)]
        self.source
            .as_ref()
            .map(|err| err.as_ref() as &(dyn Error + 'static))
    }
}

impl From<ParseError> for std::io::Error {
    fn from(value: ParseError) -> Self {
        Self::new(std::io::ErrorKind::InvalidData, value)
    }
}
