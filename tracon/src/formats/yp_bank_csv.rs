use std::{
    io::{BufRead, BufReader, Read, Write},
};

use crate::{
    Records, error::ConverterError, formats::{
        Format,
        yp_record::YPRecord,
    }
};


/**

## Description

This is a comma-separated text file (`CSV`) designed to store transaction data.
The file has a strict structure: a mandatory header line and subsequent lines, each representing a single transaction.

```txt
TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION
1000000000000000,DEPOSIT,0,9223372036854775807,100,1633036860000,FAILURE,"Record number 1"
1000000000000001,TRANSFER,9223372036854775807,9223372036854775807,200,1633036920000,PENDING,"Record number 2"


 */
#[derive(Debug, Default)]
pub struct YPBankCsv {
    pub records: Records,
}

impl Format for YPBankCsv {
    /**
    ### Description:

    This funciton used for collect transaction record from `YPBankCsv` format.

     */
    fn import<R>(buf: &mut R) -> Result<Self, ConverterError>
    where
        Self: Sized,
        R: Read,
    {
        let mut csv = Self::default();
        let buf = BufReader::new(buf);
        // start parse record line by line, skip header
        for line in buf.lines().skip(1) {
            let line = line?;
            // ignore empty lines
            if line.is_empty() {
                continue;
            }
            let mut record = YPRecord::default();
            let fields: Vec<&str> = line.split(',').collect();
            // check exist all fileds
            let 8 = fields.len() else {
                return Err(ConverterError::Custom(String::from(
                    "The data is incomplete",
                )));
            };
            record.tx_id = fields[0].parse()?;
            record.tx_type = fields[1].parse()?;
            record.from_user_id = fields[2].parse()?;
            record.to_user_id = fields[3].parse()?;
            record.amount = fields[4].parse()?;
            record.timestamp = fields[5].parse()?;
            record.status = fields[6].parse()?;
            record.description = fields[7].to_string();
            let _ = csv.records.insert(record.tx_id, record);
        }
        Ok(csv)
    }

    /**
    ### Description:

    This function used for write transaction records as binary `YPBankCsv` format.

     */
    fn export<W>(&self, buf: &mut W) -> Result<(), ConverterError>
    where
        W: Write,
        Self: Sized,
    {
        // write header
        let _ = buf.write(
            "TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION\n".as_bytes(),
        )?;
        // write records
        for (_, record) in &self.records {
            let _ = buf.write_fmt(format_args!(
                "{},{},{},{},{},{},{},{}\n",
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
    use crate::YPBankBin;
    use std::fs::File;
    

    #[test]
    fn import() {
        let mut file = File::open(r"tests\files\records_example.csv").unwrap();
        let csv = YPBankCsv::import(&mut file).unwrap();
        assert_eq!(csv.records.len(),1000)
    }

    #[test]
    fn export() {
        let mut out: Vec<u8> = Vec::new();
        let mut file = File::open(r"tests\files\records_example.csv").unwrap();
        let csv = YPBankCsv::import(&mut file).unwrap();
        csv.export(&mut out).unwrap();
        assert_ne!(out.len(), 0)
    }

    #[test]
    fn convert() {
        let mut file = File::open(r"tests\files\records_example.csv").unwrap();
        let csv = YPBankCsv::import(&mut file).unwrap();
        let bin: YPBankBin = csv.into();
        assert_eq!(bin.records.len(),1000)
    }

    #[test]
    fn import_fail_bin() {
        let mut file = File::open(r"tests\files\records_example.bin").unwrap();
        let bin = YPBankCsv::import(&mut file);
        match bin {
            Ok(_) => panic!("Еhe result must be an error."),
            Err(_) => {}
        }
    }

    #[test]
    fn import_fail_txt() {
        let mut file = File::open(r"tests\files\records_example.txt").unwrap();
        let bin = YPBankCsv::import(&mut file);
        match bin {
            Ok(_) => panic!("Еhe result must be an error."),
            Err(_) => {}
        }
    }
}
