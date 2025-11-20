# FIN_CONVERTER

## Description

This tool convert transaction records between several [formats](../tracon/README.md). Tool can take data from file and stdin,
be careful, tool cant take binary data format from stdin.


## Examples

```bash
.\fin_converter.exe --help
Description:

This tool read bank transactions from stdin/file, convert to select format and output to stdout/file.

Format support:
    bin - YPBankBin format
    csv - YPBankCsv format
    txt - YPbankTxt format

Examples:
    .\fin_converter.exe --file "..\..\tracon\tests\files\records_example.bin" -i bin -o txt
    .\fin_converter.exe --file "..\..\tracon\tests\files\records_example.bin" --out test.txt -i bin -o txt
    cat "..\..\tracon\tests\files\records_example.txt" | .\fin_converter.exe --stdin -i txt -o csv



Usage: fin_converter.exe [OPTIONS] --in-format <IN_FORMAT> --out-format <OUT_FORMAT> --file <FILE>

Options:
  -f, --file <FILE>              Target file name path, if set tool get data from file
      --out <OUT>                If you want save output to file, set file path
  -s, --stdin                    If set tool get data from stdin
  -i, --in-format <IN_FORMAT>    [possible values: bin, csv, txt]
  -o, --out-format <OUT_FORMAT>  [possible values: bin, csv, txt]
  -h, --help                     Print help
  -V, --version                  Print version


cat "..\..\tracon\tests\files\records_example.txt" | .\fin_converter.exe --stdin -i txt -o csv
TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION
1000000000000382,TRANSFER,6945634558389425042,6187763330544964428,38300,1633059780000,PENDING,"Record number 383"
1000000000000666,DEPOSIT,0,6772348993917308090,66700,1633076820000,FAILURE,"Record number 667"
1000000000000157,TRANSFER,9223372036854775807,9223372036854775807,15800,1633046280000,PENDING,"Record number 158"
1000000000000208,TRANSFER,6272397957007580146,9223372036854775807,20900,1633049340000,PENDING,"Record number 209"
1000000000000235,TRANSFER,1875787892117415425,5382224797040983517,23600,1633050960000,PENDING,"Record number 236"
....


.\fin_converter.exe --file "..\..\tracon\tests\files\records_example.bin" -i bin -o txt

# Record 1 (DEPOSIT)
TX_ID: 1000000000000390
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 789598457003888337
AMOUNT: 39100
TIMESTAMP: 1633060260000
STATUS: FAILURE
DESCRIPTION: "Record number 391"

# Record 2 (DEPOSIT)
TX_ID: 1000000000000996
TX_TYPE: DEPOSIT
FROM_USER_ID: 0
TO_USER_ID: 9223372036854775807
AMOUNT: 99700
TIMESTAMP: 1633096620000
STATUS: FAILURE
DESCRIPTION: "Record number 997"

# Record 3 (TRANSFER)
TX_ID: 1000000000000106
TX_TYPE: TRANSFER
FROM_USER_ID: 9223372036854775807
TO_USER_ID: 8214861154578637491
...
```