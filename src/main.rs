use std::fs;

use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "csv.pest"]
pub struct CSVParser;

fn main() {
    // let unparsed_string = fs::read_to_string("number.csv").expect("Couldn't Read the File");

    // let file = CSVParser::parse(Rule::file, &unparsed_string)
    //     .expect("Could not Parse the File")
    //     .next()
    //     .unwrap();

    // for records in file.into_inner() {
    //     for field in records.into_inner() {
    //         let curr_field = field.as_str().parse::<f64>().unwrap();
    //         println!("{curr_field:?}");
    //     }
    // }

    let parsed = CSVParser::parse(Rule::record, "123,456").unwrap();

    for pair in parsed {
        println!("{pair:?}");
    }
}
