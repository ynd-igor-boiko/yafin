use std::fs::File;
use std::io::Cursor;
use std::io::Read;
use std::io::Write;
use std::io::stdin;
use std::io::stdout;

use clap::{Parser, ValueEnum};
use tracon::ConverterError;
use tracon::Format;
use tracon::YPBankBin;
use tracon::YPBankCsv;
use tracon::YPBankTxt;

#[derive(Parser, Debug)]
#[command(name = "Transaction converter")]
#[command(version = "0.1.0")]
#[command(about = r#"
Description:

This tool read bank transactions from stdin/file, convert to select format and output to stdout/file.

Format support:
    bin - YPBankBin format
    csv - YPBankCsv format
    txt - YPbankTxt format

Examples:
    .\fin_converter.exe --file "..\..\tracon\tests\files\records_example.bin" -i bin  -o csv
    cat "..\..\tracon\tests\files\records_example.txt" | .\fin_converter.exe --stdin -i txt -o csv

"#, long_about = None)]
struct Args {
    #[arg(
        short,
        long,
        requires("in_format"),
        requires("out_format"),
        conflicts_with("stdin"),
        help = "Target file name path, if set tool get data from file"
    )]
    file: Option<String>,

    #[arg(long, help = "If you want save output to file, set file path")]
    out: Option<String>,

    #[arg(
        short,
        long,
        conflicts_with("file"),
        help = "If set tool get data from stdin"
    )]
    stdin: bool,

    #[arg(short, long, value_enum)]
    in_format: ArgsFormat,

    #[arg(short, long, value_enum)]
    out_format: ArgsFormat,
}

#[derive(Debug, Clone, ValueEnum)]
enum ArgsFormat {
    Bin,
    Csv,
    Txt,
}

fn run<R, W>(
    mut buf: R,
    mut out: W,
    in_format: ArgsFormat,
    out_format: ArgsFormat,
) -> Result<(), ConverterError>
where
    R: Read,
    W: Write,
{
    /*

    This function load transaction record by selected format.

    Function always return type YPBankBin, because transaction record fields idencial in all formats.
    All transaction structs identical and convert with records move .

    */
    let data = match in_format {
        ArgsFormat::Bin => {
            let bin = YPBankBin::import(&mut buf)?;
            bin
        }
        ArgsFormat::Txt => {
            let txt = YPBankTxt::import(&mut buf)?;
            txt.into()
        }
        ArgsFormat::Csv => {
            let csv = YPBankCsv::import(&mut buf)?;
            csv.into()
        }
    };

    if data.records.len() == 0 {
        return Err(ConverterError::Custom(String::from(
            "Parser finished success bud records not found in file. May be selected wrong format.",
        )));
    }

    // need convert to output format, because use default format `YPBankBin`
    match out_format {
        ArgsFormat::Bin => data.export(&mut out),
        ArgsFormat::Txt => Into::<YPBankTxt>::into(data).export(&mut out),
        ArgsFormat::Csv => Into::<YPBankCsv>::into(data).export(&mut out),
    }?;
    Ok(())
}

fn main() -> Result<(), ConverterError> {
    let args = Args::parse();

    // get input data buffer
    let in_traget: Box<dyn Read> = match args.stdin { // 👍
        true => {
            let mut buffer = Vec::new();
            stdin().read_to_end(&mut buffer)?;
            Box::new(Cursor::new(buffer))
        }
        false => {
            let Some(file) = args.file else {
                return Err(ConverterError::Custom(String::from("Fail get file pth")));
            };
            Box::new(File::open(file)?)
        },
    };

    // get output data buffer
    let out_target: Box<dyn Write> = match args.out { // 👍
        Some(out) => Box::new(File::create(&out)?),
        None => Box::new(stdout()),
    };

    run(in_traget, out_target, args.in_format, args.out_format)?;

    Ok(())
}

#[cfg(test)]
mod fin_converter {
    use std::{fs::File, io::Cursor};

    use crate::{ArgsFormat, run};

    macro_rules! add_success_test {
        ($file_path:expr, $out:ident ,$in_format:path, $out_format:path) => {
            let target_file_path: String = String::from($file_path);
            let first_format = $in_format;
            let second_format = $out_format;
            let file = File::open(&target_file_path).unwrap();

            let status = run(file, $out, first_format, second_format).unwrap();
            assert_eq!(status, ())
        };
    }

    #[test]
    fn bin_to_csv() {
        let out = Cursor::new(Vec::new());
        add_success_test!(
            r"..\tracon\tests\files\records_example.bin",
            out,
            ArgsFormat::Bin,
            ArgsFormat::Csv
        );
    }

    #[test]
    fn bin_to_txt() {
        let out = Cursor::new(Vec::new());
        add_success_test!(
            r"..\tracon\tests\files\records_example.bin",
            out,
            ArgsFormat::Bin,
            ArgsFormat::Txt
        );
    }

    #[test]
    fn txt_to_bin() {
        let out = Cursor::new(Vec::new());
        add_success_test!(
            r"..\tracon\tests\files\records_example.txt",
            out,
            ArgsFormat::Txt,
            ArgsFormat::Bin
        );
    }

    #[test]
    fn txt_to_csv() {
        let out = Cursor::new(Vec::new());
        add_success_test!(
            r"..\tracon\tests\files\records_example.txt",
            out,
            ArgsFormat::Txt,
            ArgsFormat::Csv
        );
    }

    #[test]
    fn csv_to_bin() {
        let out = Cursor::new(Vec::new());
        add_success_test!(
            r"..\tracon\tests\files\records_example.csv",
            out,
            ArgsFormat::Csv,
            ArgsFormat::Bin
        );
    }

    #[test]
    fn csv_to_txt() {
        let out = Cursor::new(Vec::new());
        add_success_test!(
            r"..\tracon\tests\files\records_example.csv",
            out,
            ArgsFormat::Csv,
            ArgsFormat::Txt
        );
    }
}
