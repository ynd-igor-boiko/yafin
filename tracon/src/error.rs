use std::{array::TryFromSliceError, fmt::Display, io::Error, num::ParseIntError, string::FromUtf8Error};

// #[derive(thiserror::Error)] <- livehack
#[derive(Debug)]
pub enum ConverterError {
    // this type used in BIN-format convert
    FailReadFullDataBlob,
    Io(Error),
    FromSliceError(TryFromSliceError),
    ParseIntError(ParseIntError),
    FromUtf8Error(FromUtf8Error),
    // this type use for output custom error message
    Custom(String),
}

impl std::error::Error for ConverterError {}

impl Display for ConverterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConverterError::FailReadFullDataBlob => write!(f, "Fail read full data"),
            ConverterError::Io(error) => write!(f, "IO: {}",error),
            ConverterError::FromSliceError(error) => write!(f, "FromSliceError: {}",error),
            ConverterError::ParseIntError(error) => write!(f, "ParseIntError: {}",error),
            ConverterError::FromUtf8Error(error) => write!(f, "FromUtf8Error: {}",error),
            ConverterError::Custom(error) => write!(f, "{}",error),
        }
    }
}

// nice 👍 but read about thiserror and anyhow crates for advalced industry-standard error handling
// generate implementation `From` for convert error to `ConverterError` enum
macro_rules! add_error {
    ( $(($from:ty, $to:ident)),* ) => { $(
            impl From<$from> for ConverterError {
                fn from(err: $from) -> Self {
                    ConverterError::$to(err)
                }
            }
        )*
    };
}

add_error!{
    (Error, Io),
    (FromUtf8Error, FromUtf8Error),
    (TryFromSliceError, FromSliceError),
    (ParseIntError, ParseIntError)
}
