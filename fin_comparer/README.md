# FIN_COMPARER

## Description

This tool compare two file with transaction records in several [formats](../tracon/README.md).
Tool take data from file and output transaction info list if transaction not found in one of the files.


## Examples

```bash
.\fin_comparer.exe --help
Description

Tool compare two file with bank transaction list and print not matching transaction.

Format support:
    bin - YPBankBin format
    csv - YPBankCsv format
    txt - YPbankTxt format

The tool outputs the transaction if the ID is not found in one of the files.

Examples
    .\fin_comparer.exe -f "..\..\tracon\tests\files\records_example.bin" --first-format bin -s "..\..\tracon\tests\files\records_example.csv" --second-format csv



Usage: fin_comparer.exe --first-file <FIRST_FILE> --first-format <FIRST_FORMAT> --second-file <SECOND_FILE> --second-format <SECOND_FORMAT>

Options:
  -f, --first-file <FIRST_FILE>        First file path for compare
      --first-format <FIRST_FORMAT>    [possible values: bin, csv, txt]
  -s, --second-file <SECOND_FILE>      Second file path for compare
      --second-format <SECOND_FORMAT>  [possible values: bin, csv, txt]
  -h, --help                           Print help
  -V, --version                        Print version

.\fin_comparer.exe -f "..\..\tracon\tests\files\records_example.bin" --first-format bin -s "..\..\tracon\tests\files\records_example.csv" --second-format csv
Files are identical.

# remove last two line with transaction
Get-Content -Path "..\..\tracon\tests\files\records_example.csv" | Select-Object -SkipLast 2 | Set-Content -Path "..\..\tracon\tests\files\records_example_copy.csv"

# compare again
.\fin_comparer.exe -f "..\..\tracon\tests\files\records_example.bin" --first-format bin -s "..\..\tracon\tests\files\records_example_copy.csv" --second-format csv
ID: 1000000000000999 Type: DEPOSIT From: 0 To: 3314635390654657431
ID: 1000000000000998 Type: WITHDRAWAL From: 6970770440557936650 To: 0
```