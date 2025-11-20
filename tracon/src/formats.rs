use std::io::{Read, Write};

use crate::error::ConverterError;

mod yp_bank_bin;
mod yp_bank_txt;
mod yp_bank_csv;
mod yp_record;

pub use yp_record::Records;
pub use yp_record::YPRecord;
pub use yp_record::TransactionType;
pub use yp_record::TransactionStatus;
pub use yp_bank_bin::YPBankBin;
pub use yp_bank_txt::YPBankTxt;
pub use yp_bank_csv::YPBankCsv;


/**
 
## Description

Any format must implementation`From` trait for correct use.
`import` function used for load data from any object with implementation trait `Read`.
`export` function used for export data in any object with implementation trait `Write`.

 */
pub trait Format {
    fn import<R>(buf: &mut R) -> Result<Self,ConverterError>
    where 
        R: Read,
        Self: Sized;

    fn export<W>(&self, buf: &mut W) -> Result<(),ConverterError>
    where 
        W: Write,
        Self: Sized;
}

// macros generate implementation `From` for convert between formats 👍
macro_rules! from_formats {
    ( $(($from:ty, $to:ty)),* ) => { $(
            impl From<$from> for $to {
                fn from(value: $from) -> Self {
                    Self { records: value.records }
                }
            }
        )*
    };
}

from_formats!{
    (YPBankTxt,YPBankBin),
    (YPBankTxt,YPBankCsv),
    (YPBankBin,YPBankCsv),
    (YPBankBin,YPBankTxt),
    (YPBankCsv,YPBankBin),
    (YPBankCsv,YPBankTxt)
}