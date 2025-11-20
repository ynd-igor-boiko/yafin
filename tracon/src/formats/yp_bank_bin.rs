use std::io::{Read, Write};

use crate::{
    Records, TransactionType, TransactionStatus,
    error::ConverterError,
    formats::{Format, yp_record::YPRecord},
};

// `YPBN``
const VALID_MAGIC_BYTES: [u8; 4] = [0x59, 0x50, 0x42, 0x4E];

/**
## Description

This struct intended for import and export binany transaction format.
Field `records` contain map with `transactioin id` key and `YPResord` record value.

## Format

### Record header

| Offset | Size | Field name | Description |
|----------|--------|------|------------|
| 0x00 | 4 | `MAGIC` | Magic bytes `0x59 0x50 0x42 0x4E` (`'YPBN'`) |
| 0x04 | 4 | `RECORD_SIZE` | u32. Full record size. |

All numbers in big-endian.

### Record

| Field name | Size | Type | Description |
|--------------|---------|------|-------------|
| `TX_ID` | 8 | u64 | Transaction ID |
| `TX_TYPE` | 1 | u8 (0 = DEPOSIT, 1 = TRANSFER, 2 = WITHDRAWAL) | Transaction type |
| `FROM_USER_ID` | 8 | u64 | Senders account id ; `0` for DEPOSIT. |
| `TO_USER_ID` | 8 | u64 | Recipients account; `0` for WITHDRAWAL. |
| `AMOUNT` | 8 | i64 | Accrual amount. If the number is positive - accrual. If negative - write off. |
| `TIMESTAMP` | 8 | u64 | Timestamp transaaction (Unix). |
| `STATUS` | 1 | u8 (0 = SUCCESS, 1 = FAILURE, 2 = PENDING) | |
| `DESC_LEN` | 4 | u32 | Description size UTF-8. |
| `DESCRIPTION` | `DESC_LEN` size | UTF-8 | |

 */
#[derive(Debug, Default)]
pub struct YPBankBin {
    pub records: Records,
}

impl Format for YPBankBin {
    /**
    ### Description:

    This funciton used for collect transaction record from `YPBankBin` binary format.

     */
    fn import<R>(buff: &mut R) -> Result<Self, ConverterError>
    where
        Self: Sized,
        R: Read,
    {
        let mut bin = Self::default();
        // buffer for one record binary data
        let mut record_bytes: Vec<u8> = Vec::with_capacity(128);
        // read while data started with `YPBN`
        while bin.magic_bytes_exist(buff)? != 0 {
            let mut record = YPRecord::default();
            let mut offset = 0;
            let size = bin.get_record_size(buff)?;
            // get full recrod buffer by size
            let mut record_take = buff.by_ref().take(size as u64);
            if size != record_take.read_to_end(&mut record_bytes)? {
                return Err(ConverterError::FailReadFullDataBlob);
            }
            record.tx_id =
                u64::from_be_bytes(record_bytes[offset..offset + size_of::<u64>()].try_into()?);
            offset += size_of::<u64>();
            record.tx_type =
                u8::from_be_bytes(record_bytes[offset..offset + size_of::<u8>()].try_into()?)
                    .into();
            if let TransactionType::NULL = record.tx_type {
                return Err(ConverterError::Custom(String::from(
                    "Fail convert 'transaction id' filed from BIN-format.",
                )));
            };
            offset += size_of::<u8>();
            record.from_user_id =
                u64::from_be_bytes(record_bytes[offset..offset + size_of::<u64>()].try_into()?);
            offset += size_of::<u64>();
            record.to_user_id =
                u64::from_be_bytes(record_bytes[offset..offset + size_of::<u64>()].try_into()?);
            offset += size_of::<u64>();
            record.amount =
                i64::from_be_bytes(record_bytes[offset..offset + size_of::<u64>()].try_into()?);
            offset += size_of::<u64>();
            record.timestamp =
                u64::from_be_bytes(record_bytes[offset..offset + size_of::<u64>()].try_into()?);
            offset += size_of::<u64>();
            record.status =
                u8::from_be_bytes(record_bytes[offset..offset + size_of::<u8>()].try_into()?)
                    .into();
            if let TransactionStatus::NULL = record.status {
                return Err(ConverterError::Custom(String::from(
                    "Fail convert 'status' filed from BIN-format.",
                )));
            };
            offset += size_of::<u8>();
            record.desc_len =
                u32::from_be_bytes(record_bytes[offset..offset + size_of::<u32>()].try_into()?);
            if record.desc_len != 0 {
                offset += size_of::<u32>();
                record.description = String::from_utf8(
                    record_bytes[offset..offset + (record.desc_len as usize)].to_vec(),
                )?;
            }
            let _ = bin.records.insert(record.tx_id, record);
            record_bytes.clear();
        }
        Ok(bin)
    }

    /**
    ### Description:

    This function used for write transaction records as binary `YPBankBin` format.

     */
    fn export<W>(&self, buf: &mut W) -> Result<(), ConverterError>
    where
        W: Write,
        Self: Sized,
    {
        for (_, record) in &self.records {
            // calculate full size with recrod (46 is a record size without description)
            let record_size: u32 = 46 + record.desc_len;
            buf.write_all(&VALID_MAGIC_BYTES)?; // nice usage of binary headders 👍
            buf.write_all(&record_size.to_be_bytes())?;
            buf.write_all(&record.tx_id.to_be_bytes())?;
            buf.write_all(&record.tx_type.to_u8().to_be_bytes())?;
            buf.write_all(&record.from_user_id.to_be_bytes())?;
            buf.write_all(&record.to_user_id.to_be_bytes())?;
            buf.write_all(&record.amount.to_be_bytes())?;
            buf.write_all(&record.timestamp.to_be_bytes())?;
            buf.write_all(&record.status.to_u8().to_be_bytes())?;
            buf.write_all(&record.desc_len.to_be_bytes())?;
            buf.write_all(&record.description.as_bytes())?;
        }
        let _ = buf.flush()?;
        Ok(())
    }
}

impl YPBankBin {
    pub fn test() {}

    /**

    ### Description

    Function extract record size from bytes.

    ### Return

    Return next record size.

    */
    pub(crate) fn get_record_size<T: Read>(
        &mut self,
        buff: &mut T,
    ) -> Result<usize, ConverterError> {
        let mut size_buff: [u8; 4] = [0; 4];
        if size_buff.len() != buff.read(&mut size_buff)? {
            return Err(ConverterError::FailReadFullDataBlob);
        }
        Ok(u32::from_be_bytes(size_buff) as usize)
    }

    /**

    ### Description:

    Function check `YPBN` magic bytes.

    ### Return:

    Return 0 if end of read. Error if bytes not match and magic bytes size if success.

     */
    pub(crate) fn magic_bytes_exist<T: Read>(
        &mut self,
        buff: &mut T,
    ) -> Result<usize, ConverterError> {
        let mut magic: [u8; 4] = [0; 4];
        let count = buff.read(magic.as_mut_slice())?;
        if count == 0 {
            return Ok(0);
        } else {
            match magic {
                VALID_MAGIC_BYTES => Ok(count),
                magic => Err(ConverterError::Custom(format!(
                    "Magic bytes dont match: {:?}",
                    magic
                ))),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::YPBankTxt;
    use std::fs::File;

    #[test]
    fn import() {
        let mut file = File::open(r"tests\files\records_example.bin").unwrap();
        let bin = YPBankBin::import(&mut file).unwrap();
        assert_eq!(bin.records.len(), 1000)
    }

    #[test]
    fn export() {
        let mut out: Vec<u8> = Vec::new();
        let mut file = File::open(r"tests\files\records_example.bin").unwrap();
        let bin = YPBankBin::import(&mut file).unwrap();
        bin.export(&mut out).unwrap();
        assert_ne!(out.len(), 0)
    }

    #[test]
    fn convert() {
        let mut file = File::open(r"tests\files\records_example.bin").unwrap();
        let bin = YPBankBin::import(&mut file).unwrap();
        let txt: YPBankTxt = bin.into();
        assert_eq!(txt.records.len(), 1000)
    }

    #[test]
    fn import_fail_txt() {
        let mut file = File::open(r"tests\files\records_example.txt").unwrap();
        let bin = YPBankBin::import(&mut file);
        match bin {
            Ok(_) => panic!("Еhe result must be an error."),
            Err(_) => {}
        }
    }

    #[test]
    fn import_fail_csv() {
        let mut file = File::open(r"tests\files\records_example.csv").unwrap();
        let bin = YPBankBin::import(&mut file);
        match bin {
            Ok(_) => panic!("Еhe result must be an error."),
            Err(_) => {}
        }
    }
}
