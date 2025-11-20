
//! ## Description
//! 
//! This crate for work with transaction record. Any format support `import` and `export` methods.
//! `Import` method allowed any value with implementaion `Read` trait.
//! `Export` method allowed any value with implementaion `Write` trait.
//! Convert between any formats wokrs over `records` field move and not take time.
//! 
//! ## Records fields
//! 
//! `YPRecords` struct:
//! * `tx_id` - transaction operaiton id
//! * `tx_type` - transaction operation type
//! * `from_user_id` - source user id (if tx_type equals DEPOSIT set 0)
//! * `to_user_id` - destination user id (if tx_type equals WITHDRAWAL set 0)
//! * `amount` - positive value for addition and negative for write-downs
//! * `timestamp` - time transaction
//! * `statue` - transaction result
//! * `desc_len` - description size
//! * `description`
//! 
//! ## Formats
//! 
//! ### YPBankCsv
//! 
//! This is a comma-separated text file (`CSV`) designed to store transaction data.
//! The file has a strict structure: a mandatory header line and subsequent lines, each representing a single transaction.
//! 
//! ```txt
//! TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION
//! 1000000000000000,DEPOSIT,0,9223372036854775807,100,1633036860000,FAILURE,"Record number 1"
//! 1000000000000001,TRANSFER,9223372036854775807,9223372036854775807,200,1633036920000,PENDING,"Record number 2"
//! ```
//! 
//! ### YPBankTxt
//! 
//! The YPBankText file format is a text structure used to store transaction records.
//! Each file consists of consecutive transaction records.
//! The format is designed in such a way that it is understandable to the user and it is easy to parse programmatically.
//! 
//! ```txt
//! # Record 1 (Deposit)
//! TX_ID: 1234567890123456
//! TX_TYPE: DEPOSIT
//! FROM_USER_ID: 0
//! TO_USER_ID: 9876543210987654
//! AMOUNT: 10000
//! TIMESTAMP: 1633036800000
//! STATUS: SUCCESS
//! DESCRIPTION: "Terminal deposit"
//! 
//! # Record 2 (Transfer)
//! TX_ID: 2312321321321321
//! TIMESTAMP: 1633056800000
//! STATUS: FAILURE
//! TX_TYPE: TRANSFER
//! FROM_USER_ID: 1231231231231231
//! TO_USER_ID: 9876543210987654
//! AMOUNT: 1000
//! DESCRIPTION: "User transfer"
//! ```
//! 
//! ### YPBankBin
//! 
//! This is a compact, binary representation of transaction data.
//! The file is a sequential stream of records. Each entry starts with a small header that simplifies parsing and verification.
//! 
//! Format `[magic][record_size][record...][magic][record_size][record...]...`
//! 
//! **Format**
//! 
//! **Record header**
//! 
//! | Offset | Size | Field name | Description |
//! |----------|--------|------|------------|
//! | 0x00 | 4 | `MAGIC` | Magic bytes `0x59 0x50 0x42 0x4E` (`'YPBN'`) |
//! | 0x04 | 4 | `RECORD_SIZE` | u32. Full record size. |
//! 
//! All numbers in big-endian.
//! 
//! **Record**
//! 
//! | Field name | Size | Type | Description |
//! |--------------|---------|------|-------------|
//! | `TX_ID` | 8 | u64 | Transaction ID |
//! | `TX_TYPE` | 1 | u8 (0 = DEPOSIT, 1 = TRANSFER, 2 = WITHDRAWAL) | Transaction type |
//! | `FROM_USER_ID` | 8 | u64 | Senders account id ; `0` for DEPOSIT. |
//! | `TO_USER_ID` | 8 | u64 | Recipients account; `0` for WITHDRAWAL. |
//! | `AMOUNT` | 8 | i64 | Accrual amount. If the number is positive - accrual. If negative - write off. |
//! | `TIMESTAMP` | 8 | u64 | Timestamp transaaction (Unix). |
//! | `STATUS` | 1 | u8 (0 = SUCCESS, 1 = FAILURE, 2 = PENDING) | |
//! | `DESC_LEN` | 4 | u32 | Description size UTF-8. |
//! | `DESCRIPTION` | `DESC_LEN` size | UTF-8 | |
//! 
//! ## Examples
//! 
//! **Import**
//! 
//! ```
//! use tracon::{YPBankBin,Format};
//! use std::fs::File;
//! let mut file = File::open(r"..\tracon\tests\files\records_example.bin").unwrap();
//! let bin = YPBankBin::import(&mut file);
//! match bin {
//!     Ok(bin) => println!("import success"),
//!     Err(error) => println!("fail inport: {}",error),
//! }
//! ```
//! 
//! **Export**
//! 
//! ```
//! use tracon::{YPBankCsv,Format};
//! use std::io::Cursor;
//! use std::fs::File;
//! let mut file = File::open(r"..\tracon\tests\files\records_example.csv").unwrap();
//! let csv = YPBankCsv::import(&mut file);
//! match csv {
//!     Ok(csv) => {
//!         println!("import success");
//!         let mut buff: Vec<u8> = Vec::new();
//!         let result = csv.export(&mut Cursor::new(buff));
//!         match result {
//!             Ok(_) => println!("export success"),
//!             Err(error) => println!("fail error: {}",error),
//!         };
//!     },
//!     Err(error) => println!("fail inport: {}",error),
//! }
//! ```
//! 
//! ## Custom format
//! 
//! If you want add custom format:
//! * implementation trait `Format`
//! * implementation traint `From` for convert to other format
//! 

mod formats;
mod error;

// Crate errors
pub use error::ConverterError;

// Formats export
pub use formats::YPBankBin;
pub use formats::YPBankTxt;
pub use formats::YPBankCsv;
pub use formats::YPRecord;
pub use formats::Records;
pub use formats::TransactionType;
pub use formats::TransactionStatus;
pub use formats::Format; // 👍