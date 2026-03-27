use std::{fs::File, io::Read};

use crate::RecordArgs;
use inquire::{CustomType, Select, validator::Validation};

struct Args {
    category: String,
    value: String,
}

pub fn record(record_args: RecordArgs) {
    match record_args.args {
        None => {
            select_record_args();
        }
        Some(record_args) => {
            println!("record_args Some: {:?}", record_args)
        }
    }
}

fn select_record_args() {
    let args: Args = Args {
        category: select_category(),
        value: input_value(),
    };

    println!("category={},value={}", args.category, args.value);
}

fn select_category() -> String {
    let mut category_list_file = File::open("${path}").unwrap();
    let mut category_list_string: String = String::new();
    category_list_file
        .read_to_string(&mut category_list_string)
        .unwrap();
    let category_list: Vec<String> = category_list_string
        .split("\n")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let selected_category = Select::new("Select a category", category_list)
        .prompt()
        .unwrap();

    return selected_category;
}

fn input_value() -> String {
    let value = CustomType::<f64>::new("value")
        .with_error_message("not a number")
        .with_validator(|input: &f64| {
            if *input > 0.0 {
                Ok(Validation::Valid)
            } else {
                Ok(Validation::Invalid("Value must be greater than 0".into()))
            }
        })
        .prompt()
        .unwrap()
        .to_string();

    return value;
}
