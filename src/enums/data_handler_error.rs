use std::fmt;
use std::io;
use serde_json;

#[derive(Debug)]
pub enum DataHandlerError {
    Io(io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for DataHandlerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DataHandlerError::Io(e) => write!(f, "IO error: {}", e),
            DataHandlerError::Json(e) => write!(f, "JSON error: {}", e),
        }
    }
}

impl std::error::Error for DataHandlerError {}

impl From<io::Error> for DataHandlerError {
    fn from(err: io::Error) -> Self {
        DataHandlerError::Io(err)
    }
}

impl From<serde_json::Error> for DataHandlerError {
    fn from(err: serde_json::Error) -> Self {
        DataHandlerError::Json(err)
    }
}