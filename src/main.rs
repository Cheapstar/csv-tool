use std::{collections::HashMap, fs};

use pest::{Parser, iterators::Pair};
use pest_derive::Parser;

use crate::json_parser::{JSONParser, Rule, ast_gen, serialize_json};

mod csv_parser;
mod ini_parser;
mod json_parser;

fn main() {
    // JSON Parser
    let unparsed_string = fs::read_to_string("json.json").unwrap();

    let parsed_string = JSONParser::parse(Rule::file, &unparsed_string)
        .expect("Expected Parsed JSON string")
        .next() // get the first pair which follows rule file
        .unwrap();

    let gen_ast = ast_gen(parsed_string);
    let ser_ast = serialize_json(&gen_ast);

    println!("{ser_ast}");
}
