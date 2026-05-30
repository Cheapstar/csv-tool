use std::{collections::HashMap, fs};

use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "ini.pest"]
pub struct CSVParser;

pub enum JSONValue<'a> {
    // since rust does not allow making random struct
    // we create our own object using vectors
    // each value is a tuple (key,value)
    // this is also recursive
    Object(Vec<(&'a str, JSONValue<'a>)>),
    Array(Vec<JSONValue<'a>>),
    String(&'a str),
    Number(f64),
    Boolean(bool),
    Null,
}

pub fn serialize_json(obj: &JSONValue) -> String {
    match obj {
        JSONValue::Object(items) => {
            let v: Vec<_> = items
                .iter()
                .map(|(name, value)| format!("\"{}\":{}", name, serialize_json(value)))
                .collect();
            format!("{{{}}}", v.join(","))
        }
        JSONValue::Array(jsonvalues) => {
            let v: Vec<_> = jsonvalues.iter().map(serialize_json).collect();
            format!("[{}]", v.join(","))
        }
        JSONValue::String(s) => format!("\"{}\"", s),
        JSONValue::Number(n) => format!("{}", n),
        JSONValue::Boolean(b) => format!("{}", b),
        JSONValue::Null => format!("null"),
    }
}

fn main() {
    // JSON Parser
}

pub struct Section {
    name: String,
    pairs: HashMap<String, String>,
}

fn ini_parser() {
    let unparsed_string = fs::read_to_string("ini.ini").expect("Could not Read the File");
    let parsed_file = CSVParser::parse(Rule::file, &unparsed_string)
        .expect("Expected Parsed String") // this will give array of pairs fulfilling the rules
        .next() // we take the first value
        .unwrap();

    let mut line_count = 0;
    let mut section_name = String::from("_");

    let mut section = Section {
        name: String::new(),
        pairs: HashMap::new(),
    };

    // iterate over the line of pairs contained in the first value
    for line in parsed_file.into_inner() {
        let rule = line.as_rule();
        println!("{rule:?}");
        line_count += 1;
        println!("Parsing Line : {line_count}");

        for parsed_line in line.into_inner() {
            let rule = parsed_line.as_rule();
            println!("{rule:?}");
            match parsed_line.as_rule() {
                Rule::pair => {
                    if !section.pairs.contains_key(&section_name) {
                        section.pairs.insert(section_name.to_owned(), String::new());
                    }

                    section
                        .pairs
                        .entry(section_name.to_owned())
                        .and_modify(|v| {
                            v.push_str(parsed_line.as_str());
                        })
                        .or_insert(String::new());
                }
                Rule::section => {
                    section_name = parsed_line.as_str().to_owned();
                }
                Rule::newline => {}
                _ => unreachable!(),
            }
        }
    }

    for (key, value) in section.pairs.iter() {
        println!("Section is : {key}");
        println!("Value is : {value}");
    }
}
