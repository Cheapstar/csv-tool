use std::{collections::HashMap, fs};

use pest::{Parser, iterators::Pair};
use pest_derive::Parser;
#[derive(Parser)]
#[grammar = "json.pest"]
pub struct JSONParser;

#[derive(Debug)]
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

pub fn ast_gen(parsed_val: Pair<'_, Rule>) -> JSONValue {
    match parsed_val.as_rule() {
        Rule::object => {
            let mut obj = Vec::<(&'_ str, JSONValue<'_>)>::new();
            // this is the object which will contain
            // {pair,pair,pair,...}
            for pair in parsed_val.into_inner() {
                let mut prop: (&str, JSONValue<'_>) = ("", JSONValue::Null);

                let mut pair_iter = pair.into_inner();
                let prop_name_string = pair_iter.next().unwrap();

                // we have to do into inner here cuz string is compound atomic and there is "inner" Rule uhaaauhaaa!!
                prop.0 = prop_name_string.into_inner().next().unwrap().as_str();

                let prop_name_value = pair_iter.next().unwrap();

                // setting the value
                prop.1 = ast_gen(prop_name_value);

                // how will rust know which enum variant is this
                obj.push(prop);
            }

            JSONValue::Object(obj)
        }
        Rule::array => {
            let mut arr = Vec::<JSONValue>::new();
            for item in parsed_val.into_inner() {
                let resultant_val = ast_gen(item);
                arr.push(resultant_val);
            }
            JSONValue::Array(arr)
        }
        Rule::string => {
            // get the inner
            let string_val = parsed_val.into_inner().next().unwrap();
            JSONValue::String(string_val.as_str())
        }
        Rule::number => {
            let parsed_number_string = parsed_val.as_str();
            let parsed_number = parsed_number_string.parse::<f64>().unwrap();
            JSONValue::Number(parsed_number)
        }
        Rule::bool => {
            let parsed_bool_string = parsed_val.as_str();
            let parsed_bool = parsed_bool_string.parse::<bool>().unwrap();
            JSONValue::Boolean(parsed_bool)
        }
        Rule::null => JSONValue::Null,
        Rule::file
        | Rule::EOI
        | Rule::pair
        | Rule::value
        | Rule::inner
        | Rule::char
        | Rule::WHITESPACE => unreachable!(),
    }
}

fn json_parse() {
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
