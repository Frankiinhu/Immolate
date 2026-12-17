use std::fmt;

/// Result type used across the `immolate` crate.
pub type Result<T> = std::result::Result<T, ImmolateError>;

/// Errors returned by Immolate's seed parsing, OpenCL host, and search APIs.
#[derive(Debug)]
pub enum ImmolateError {
    /// A seed string was longer than 8 characters or contained invalid characters.
    InvalidSeed(String),
    /// An item, deck, stake, or filter name could not be resolved.
    NotFound(String),
    /// Invalid CLI or configuration argument.
    InvalidArgument(String),
    /// Failed to load the OpenCL shared library (`OpenCL.dll` / `libOpenCL.so`).
    OpenClUnavailable(String),
    /// An OpenCL API call returned a non-zero error code.
    OpenCl {
        code: i32,
        context: &'static str,
    },
    /// OpenCL kernel compilation failed with a compiler build log.
    OpenClBuildFailure {
        log: String,
    },
    /// Filesystem I/O error when loading `.cl` kernels or filters.
    Io(std::io::Error),
}

impl fmt::Display for ImmolateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSeed(msg) => write!(f, "invalid seed: {msg}"),
            Self::NotFound(msg) => write!(f, "not found: {msg}"),
            Self::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            Self::OpenClUnavailable(msg) => write!(f, "OpenCL unavailable: {msg}"),
            Self::OpenCl { code, context } => {
                write!(f, "OpenCL error {code} while {context}")
            }
            Self::OpenClBuildFailure { log } => {
                write!(f, "OpenCL build failure:\n{log}")
            }
            Self::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for ImmolateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ImmolateError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}
