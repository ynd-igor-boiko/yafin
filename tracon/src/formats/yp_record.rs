use std::{collections::HashMap, fmt::Display, str::FromStr};

use crate::error::ConverterError;

pub type TransactionId = u64;
pub type Records = HashMap<TransactionId,YPRecord>;

/**
 
## Description

### Fields
* DEPOSIT - adding funds to your account
* TRANSFER - transfer of assets
* WITHDRAWAL - withdrawal of funds
* NULL - this type use for check correct parse input data

 */
#[derive(Default, Debug, Clone)]
pub enum TransactionType {
    #[default]
    DEPOSIT,
    TRANSFER,
    WITHDRAWAL,
    NULL,
}



impl TransactionType {
    /// this method use for correct convert transaction type to number and 
    /// use for export to binary data
    pub(crate) fn to_u8(&self) -> u8 {
        match &self {
            TransactionType::DEPOSIT => 0,
            TransactionType::TRANSFER => 1,
            TransactionType::WITHDRAWAL => 2,
            TransactionType::NULL => 3,
        }
    }
}


impl From<u8> for TransactionType {
    fn from(value: u8) -> Self {
        match value {
            0 => TransactionType::DEPOSIT,
            1 => TransactionType::TRANSFER,
            2 => TransactionType::WITHDRAWAL,
            _ => TransactionType::NULL,
        }
    }
}

impl FromStr for TransactionType {
    type Err = ConverterError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "DEPOSIT" => Ok(TransactionType::DEPOSIT),
            "TRANSFER" => Ok(TransactionType::TRANSFER),
            "WITHDRAWAL" => Ok(TransactionType::WITHDRAWAL),
            _ => Err(ConverterError::Custom(format!(
                "Fail convert string to TXID: {}", s
            ))),
        }
    }
}

impl Display for TransactionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionType::DEPOSIT => write!(f,"DEPOSIT"),
            TransactionType::TRANSFER => write!(f,"TRANSFER"),
            TransactionType::WITHDRAWAL => write!(f,"WITHDRAWAL"),
            TransactionType::NULL => write!(f,"NULL"),
        }
    }
}


/**

## Description

### Fields
* SUCCESS
* FAILURE
* PENDING
* NULL - this type use for check correct parse input data

*/
#[derive(Default, Debug, Clone)]
pub enum TransactionStatus {
    SUCCESS,
    #[default]
    FAILURE,
    PENDING,
    NULL,
}

impl TransactionStatus {
    /// this method use for correct convert transaction type to number and 
    /// use for export to binary data
    pub(crate) fn to_u8(&self) -> u8 {
        match &self {
            TransactionStatus::SUCCESS => 0,
            TransactionStatus::FAILURE => 1,
            TransactionStatus::PENDING => 2,
            TransactionStatus::NULL => 3,
        }
    }
}

impl From<u8> for TransactionStatus {
    fn from(value: u8) -> Self {
        match value {
            0 => TransactionStatus::SUCCESS,
            1 => TransactionStatus::FAILURE,
            2 => TransactionStatus::PENDING,
            _ => TransactionStatus::NULL,
        }
    }
}

impl FromStr for TransactionStatus {
    type Err = ConverterError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SUCCESS" => Ok(TransactionStatus::SUCCESS),
            "FAILURE" => Ok(TransactionStatus::FAILURE),
            "PENDING" => Ok(TransactionStatus::PENDING),
            _ => Err(ConverterError::Custom(format!(
                "Fail convert &str to YPStatus: {}", s
            ))),
        }
    }
}

impl Display for TransactionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransactionStatus::SUCCESS => write!(f,"SUCCESS"),
            TransactionStatus::FAILURE => write!(f,"FAILURE"),
            TransactionStatus::PENDING => write!(f,"PENDING"),
            TransactionStatus::NULL => write!(f,"NULL"),
        }
    }
}

/**
### Records fields:
* tx_id - transaction operaiton id
* tx_type - transaction operation type
* from_user_id - source user id (if tx_type equals DEPOSIT set 0)
* to_user_id - destination user id (if tx_type equals WITHDRAWAL set 0)
* amount - positive value for addition and negative for write-downs
* timestamp - time transaction
* statue - transaction result
* desc_len - description size
* description
 */
#[derive(Default, Debug, Clone)]
pub struct YPRecord {
    pub tx_id: TransactionId,
    pub tx_type: TransactionType,
    pub from_user_id: u64,
    pub to_user_id: u64,
    pub amount: i64,
    pub timestamp: u64,
    pub status: TransactionStatus,
    pub desc_len: u32,
    pub description: String,
}