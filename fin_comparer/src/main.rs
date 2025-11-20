use std::fs::File;
use std::io::Read;

use clap::{Parser, ValueEnum};
use tracon::ConverterError;
use tracon::Format;
use tracon::YPBankBin;
use tracon::YPBankCsv;
use tracon::YPBankTxt;

#[derive(Parser, Debug)]
#[command(name = "Transaction comparer")]
#[command(version = "0.1.0")]
// had never saw someone using r# string with clap description, clever 👍
#[command(about = r#"
Description

Tool compare two file with bank transaction list and print not matching transaction.

Format support:
    bin - YPBankBin format
    csv - YPBankCsv format
    txt - YPbankTxt format

The tool outputs the transaction if the ID is not found in one of the files.

Examples
    .\fin_comparer.exe -f "..\..\tracon\tests\files\records_example.bin" --first-format bin -s "..\..\tracon\tests\files\records_example.csv" --second-format csv

"#, long_about = None)]
struct Args {
    #[arg(short, long, help = "First file path for compare")]
    first_file: String,

    #[arg(long, value_enum)]
    first_format: ArgsFormat,

    #[arg(short, long, help = "Second file path for compare")]
    second_file: String,

    #[arg(long, value_enum)]
    second_format: ArgsFormat,
}

#[derive(Debug, Clone, ValueEnum)]
enum ArgsFormat {
    Bin,
    Csv,
    Txt,
}

/**

This function load transaction record by selected format.

Function always return type YPBankBin, because transaction record fields idencial in all formats.
All transaction structs identical and convert with records move.

*/
fn load_record<R: Read>(mut file: R, format: ArgsFormat) -> Result<YPBankBin, ConverterError> {
    match format {
        ArgsFormat::Bin => {
            let bin = YPBankBin::import(&mut file)?;
            Ok(bin)
        }
        ArgsFormat::Txt => {
            let txt = YPBankTxt::import(&mut file)?;
            Ok(txt.into())
        }
        ArgsFormat::Csv => {
            let csv = YPBankCsv::import(&mut file)?;
            Ok(csv.into())
        }
    }
}

/**

Function compare two map records and print record if it not found for any structs.

*/
fn compare(f: YPBankBin, mut s: YPBankBin) -> bool {
    let mut files_is_idential = true;
    for (tx_id, record) in f.records {
        if let None = s.records.remove(&tx_id) {
            if files_is_idential {
                files_is_idential = false;
            }
            println!(
                "ID: {} Type: {} From: {} To: {}",
                tx_id, record.tx_type, record.from_user_id, record.to_user_id
            )
        }
    }
    if s.records.len() != 0 {
        files_is_idential = false;
        s.records.iter().for_each(|(tx_id, record)| {
            println!(
                "ID: {} Type: {} From: {} To: {}",
                tx_id, record.tx_type, record.from_user_id, record.to_user_id
            )
        });
    }
    files_is_idential
}

fn run<R: Read>(
    first_target: R,
    second_target: R,
    first_target_format: ArgsFormat,
    second_target_format: ArgsFormat,
) -> Result<bool, ConverterError> {
    let f_records = load_record(first_target, first_target_format)?;

    if f_records.records.len() == 0 {
        return Err(ConverterError::Custom(String::from(
            "Parser finished success bud records not found in first file. May be selected wrong format.",
        )));
    }

    let s_records = load_record(second_target, second_target_format)?;

    if s_records.records.len() == 0 {
        return Err(ConverterError::Custom(String::from(
            "Parser finished success bud records not found in second file. May be selected wrong format.",
        )));
    }

    if compare(f_records, s_records) {
        println!("Files are identical.");
        Ok(true)
    } else {
        Ok(false)
    }
}

fn main() -> Result<(), ConverterError> {
    let args = Args::parse();
    let f_file = File::open(&args.first_file)?;
    let s_file = File::open(&args.second_file)?;
    run(f_file, s_file, args.first_format, args.second_format)?;
    Ok(())
}

#[cfg(test)]
mod fin_comparer {
    use crate::{ArgsFormat, run};
    use std::{fs::File, io::Cursor};
    use tracon::{Format, YPBankBin, YPBankCsv, YPRecord};

    #[test]
    fn files_identical() {
        let first_target_file_path: String =
            String::from(r"..\tracon\tests\files\records_example.bin");
        let first_type: ArgsFormat = ArgsFormat::Bin;
        let second_target_file_path: String =
            String::from(r"..\tracon\tests\files\records_example.csv");
        let second_type = ArgsFormat::Csv;
        let f_file = File::open(&first_target_file_path).unwrap();
        let s_file = File::open(&second_target_file_path).unwrap();
        let status = run(f_file, s_file, first_type, second_type).unwrap();
        assert_eq!(status, true);
    }

    #[test]
    fn files_different() {
        // open files and import transaction records
        let first_target_file_path: String =
            String::from(r"..\tracon\tests\files\records_example.bin");
        let second_target_file_path: String =
            String::from(r"..\tracon\tests\files\records_example.csv");
        let mut f_file = File::open(&first_target_file_path).unwrap();
        let mut s_file = File::open(&second_target_file_path).unwrap();
        let mut bin = YPBankBin::import(&mut f_file).unwrap();
        let mut csv = YPBankCsv::import(&mut s_file).unwrap();
        // add record for function return `false` and print with record info
        bin.records.insert(
            1,
            YPRecord {
                tx_id: 1,
                tx_type: tracon::TransactionType::TRANSFER,
                from_user_id: 0,
                to_user_id: 111,
                amount: 876,
                timestamp: 87234,
                status: tracon::TransactionStatus::SUCCESS,
                desc_len: 0,
                description: String::new(),
            },
        );
        // convert records to buffer
        let mut f_buf: Vec<u8> = Vec::new();
        let mut s_buf: Vec<u8> = Vec::new();
        bin.export(&mut f_buf).unwrap();
        csv.export(&mut s_buf).unwrap();
        let status = run(
            Cursor::new(f_buf),
            Cursor::new(s_buf),
            ArgsFormat::Bin,
            ArgsFormat::Csv,
        )
        .unwrap();
        assert_eq!(status, false);

        // remove added record
        bin.records.remove(&1);
        // add record for second transaction lsit
        csv.records.insert(
            1,
            YPRecord {
                tx_id: 1,
                tx_type: tracon::TransactionType::TRANSFER,
                from_user_id: 0,
                to_user_id: 111,
                amount: 876,
                timestamp: 87234,
                status: tracon::TransactionStatus::SUCCESS,
                desc_len: 0,
                description: String::new(),
            },
        );
        // convert records to buffer
        let mut f_buf: Vec<u8> = Vec::new();
        let mut s_buf: Vec<u8> = Vec::new();
        bin.export(&mut f_buf).unwrap();
        csv.export(&mut s_buf).unwrap();
        let status = run(
            Cursor::new(f_buf),
            Cursor::new(s_buf),
            ArgsFormat::Bin,
            ArgsFormat::Csv,
        )
        .unwrap();
        assert_eq!(status, false);
    }
}
