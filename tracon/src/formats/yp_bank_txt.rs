use std::io::{BufRead, BufReader, Read};

use crate::{
    Records, error::ConverterError, formats::{
        Format,
        yp_record::YPRecord,
    }
};

/**

## Description

The YPBankText file format is a text structure used to store transaction records.
Each file consists of consecutive transaction records.
The format is designed in such a way that it is understandable to the user and it is easy to parse programmatically.

### Example format

```txt
# Record 1 (Deposit)
TX_ID: 1234567890123456
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 9876543210987654
AMOUNT: 10000
TIMESTAMP: 1633036800000
STATUS: SUCCESS
DESCRIPTION: "Terminal deposit"

# Record 2 (Transfer)
TX_ID: 2312321321321321
TIMESTAMP: 1633056800000
STATUS: FAILURE
TX_TYPE: TRANSFER
FROM_USER_ID: 1231231231231231
TO_USER_ID: 9876543210987654
AMOUNT: 1000
DESCRIPTION: "User transfer"
```

 */
#[derive(Debug, Default)]
pub struct YPBankTxt {
    pub records: Records,
}

impl Format for YPBankTxt {
    /**
    ### Description:

    This funciton used for collect transaction record from `YPBankTxt` format.

     */
    fn import<R>(buf: &mut R) -> Result<Self, ConverterError>
    where
        Self: Sized,
        R: Read,
    {
        let mut txt = Self::default();
        let reader = BufReader::new(buf);
        let mut record = YPRecord::default();
        // start parse data lien by line
        for line in reader.lines() {
            let line = line?;
            let data: Vec<&str> = line.split(": ").collect();
            let 2 = data.len() else {
                // if line empty then record finish
                if line.is_empty() {
                    let _ = txt.records.insert(record.tx_id, record.clone());
                    continue;
                }
                // check comment string
                match data[0].chars().next() {
                    Some(simbol) => {
                        if simbol != '#' {
                            return Err(ConverterError::Custom(String::from("Fail parse data for TXT-format.")))
                        }
                        continue;
                    },
                    None => return Err(ConverterError::Custom(String::from("Fail parse line for TXT-format.")))
                }
            };
            // get line field and value
            match data[0] {
                "DESCRIPTION" => record.description = data[1].to_string(),
                "FROM_USER_ID" => record.from_user_id = data[1].parse()?,
                "TX_ID" => record.tx_id = data[1].parse()?,
                "TO_USER_ID" => record.to_user_id = data[1].parse()?,
                "AMOUNT" => record.amount = data[1].parse()?,
                "TX_TYPE" => record.tx_type = data[1].parse()?,
                "STATUS" => record.status = data[1].parse()?,
                "TIMESTAMP" => record.timestamp = data[1].parse()?,
                _ => return Err(ConverterError::Custom(String::from("Fail convert line as TXT-format."))),
            }
        }
        Ok(txt)
    }

    /**
    ### Description:

    This function used for write transaction records as binary `YPBankTxt` format.

     */
    fn export<W>(&self, buf: &mut W) -> Result<(), ConverterError>
    where
        W: std::io::Write,
        Self: Sized,
    {
        // enumirate and write records
        for (index, (_, record)) in self.records.iter().enumerate() {
            let _ = buf.write_fmt(format_args!(
                r#"
# Record {0} ({2})
TX_ID: {1}
TX_TYPE: {2}
FROM_USER_ID: {3}
TO_USER_ID: {4}
AMOUNT: {5}
TIMESTAMP: {6}
STATUS: {7:?}
DESCRIPTION: {8}
                "#,
                index + 1,
                record.tx_id,
                record.tx_type,
                record.from_user_id,
                record.to_user_id,
                record.amount,
                record.timestamp,
                record.status,
                record.description
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{YPBankCsv};
    use std::fs::File;
    

    #[test]
    fn import() {
        let mut file = File::open(r"tests\files\records_example.txt").unwrap();
        let txt = YPBankTxt::import(&mut file).unwrap();
        assert_eq!(txt.records.len(),1000)
    }

    #[test]
    fn export() {
        let mut out: Vec<u8> = Vec::new();
        let mut file = File::open(r"tests\files\records_example.txt").unwrap();
        let txt = YPBankTxt::import(&mut file).unwrap();
        txt.export(&mut out).unwrap();
        assert_ne!(out.len(), 0)
    }

    #[test]
    fn convert() {
        let mut file = File::open(r"tests\files\records_example.txt").unwrap();
        let txt = YPBankTxt::import(&mut file).unwrap();
        let csv: YPBankCsv = txt.into();
        assert_eq!(csv.records.len(),1000)
    }

    #[test]
    fn import_fail_bin() {
        let mut file = File::open(r"tests\files\records_example.bin").unwrap();
        let bin = YPBankTxt::import(&mut file);
        match bin {
            Ok(_) => panic!("Еhe result must be an error."),
            Err(_) => {}
        }
    }

    #[test]
    fn import_fail_csv() {
        let mut file = File::open(r"tests\files\records_example.csv").unwrap();
        let bin = YPBankTxt::import(&mut file);
        match bin {
            Ok(_) => panic!("Еhe result must be an error."),
            Err(_) => {}
        }
    }
}
