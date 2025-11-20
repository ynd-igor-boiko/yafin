# YAFIN

## Description

This repository contain cargo workspace with three crates. `tracon` lib crate for work with bank transaction. `fin_comparer` crate for compate two file and print result. `fin_comverter` crate for convert between format.

 ## [TRACON](tracon/README.md)

`tracon/test/files` firectory contains file for tests. Crate support three bank transaction format. For move information view [README](tracon/README.md) in carate.

### Example usage

 ```rust
use tracon::{YPBankCsv,Format};
use std::io::Cursor;
use std::fs::File;
let mut file = File::open(r"..\tracon\tests\files\records_example.csv").unwrap();
let csv = YPBankCsv::import(&mut file);
match csv {
    Ok(csv) => {
        println!("import success");
        let mut buff: Vec<u8> = Vec::new();
        let result = csv.export(&mut Cursor::new(buff));
        match result {
            Ok(_) => println!("export success"),
            Err(error) => println!("fail error: {}",error),
        };
    },
    Err(error) => println!("fail inport: {}",error),
}
 ```

 ## [FIN_CONVERTER](fin_converter/README.md)

Converter support take data from stdin and file. Output to stdout or file.
For move information view [README](fin_converter/README.md) in carate.

### Example usage

 ```cmd
 .\fin_converter.exe --file "..\..\tracon\tests\files\records_example.bin" -i bin  -o csv
 TX_ID,TX_TYPE,FROM_USER_ID,TO_USER_ID,AMOUNT,TIMESTAMP,STATUS,DESCRIPTION
1000000000000418,TRANSFER,1460407709257352336,9223372036854775807,41900,1633061940000,PENDING,"Record number 419"
1000000000000419,WITHDRAWAL,9223372036854775807,0,42000,1633062000000,SUCCESS,"Record number 420"
1000000000000392,WITHDRAWAL,8588327219157365412,0,39300,1633060380000,SUCCESS,"Record number 393"
1000000000000487,TRANSFER,553421681627782121,9223372036854775807,48800,1633066080000,PENDING,"Record number 488"
1000000000000306,DEPOSIT,0,9223372036854775807,30700,1633055220000,FAILURE,"Record number 307"
1000000000000022,TRANSFER,2726427453230700552,6016400118161143871,2300,1633038180000,PENDING,"Record number 23"
1000000000000520,TRANSFER,4072782156484767672,7968554432146622984,52100,1633068060000,PENDING,"Record number 521"
1000000000000994,TRANSFER,9223372036854775807,9223372036854775807,99500,1633096500000,PENDING,"Record number 995"
 ```

 ## [FIN_COMPARER](fin_comparer/README.md)

Tool compare two file with bank transaction list and print not matching transaction. For move information view [README](fin_comparer/README.md) in carate.

### Example usage

 ```bash
 .\fin_comparer.exe -f "..\..\tracon\tests\files\records_example.bin" --first-format bin -s "..\..\tracon\tests\files\records_example.csv" --second-format csv
 Files are identical.

# if change any input file then tool print list transaction not found in one of the files
 .\fin_comparer.exe -f "..\..\tracon\tests\files\records_example.bin" --first-format bin -s "..\..\tracon\tests\files\records_example.csv" --second-format csv
 ID: 1000000000000022 Type: TRANSFER From: 2726427453230700552 To: 6016400118161143871
 ```
