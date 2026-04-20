use crate::structs::JsonDataHandler::JsonDataHandler;
use crate::structs::SalaryStruct::SalaryStruct;
use crate::traits::DataHandler::DataHandler;
use serde::{Deserialize, Serialize};
use clap::Command;
use clap::{command, Parser, Arg};

mod structs;
mod traits;
pub mod enums;

fn main() {

    let matches = Command::new("he_calc")
        .version("0.1.0")
        .author("João Pedro")
    .subcommand(Command::new("calculate")
        .about("Calculates the extra hours")
        .arg(
            Arg::new("salary")
                .short('s')
                .long("salary")
                .value_parser(clap::value_parser!(f64))
                .help("The salary of the employee"))
        .arg(
            Arg::new("weight")
                .short('w')
                .long("weight")
                .required(false)
                .value_parser(clap::value_parser!(f64))
                .help("The weight of the extra hours"))
        .arg(
            Arg::new("hours")
                .long("hours")
                .required(true)
                .value_parser(clap::value_parser!(f64))
                .help("The number of extra hours")))
        .get_matches();


    if let Some(sub) = matches.subcommand_matches("calculate") {

        let json_handler = JsonDataHandler;

        let salary: f64 = match sub.get_one::<f64>("salary") {
            Some(s) => *s,
            None => {
                match json_handler.read_data("data.json") {
                    Ok(data) => data.salary,
                    Err(e) => {
                        println!("Salary argument not provided, and failed to read JSON: {}", e);
                        return;
                    }
                }
            }
        };    

        let weight: f64 = match sub.get_one::<f64>("weight") {
            Some(w) => *w,
            None => {
                match json_handler.read_data("data.json") {
                    Ok(data) => data.weight,
                    Err(e) => {
                        println!("Weight argument not provided, and failed to read JSON: {}", e);
                        return;
                    }
                }
            }
        };    

        let hours: f64 = sub.get_one::<f64>("hours").copied().unwrap();       
        
        let salary_struct: SalaryStruct = SalaryStruct::new(salary, weight);
        let extra: f64 = salary_struct.calculate_extra(hours);

        println!("Salary: {}", salary_struct.salary);
        println!("Extra: {}", extra );
        println!("Total: {}", salary_struct.salary + extra);

    }

    //let salary_serialized = serde_json::to_string(&salary_struct).unwrap();

    //let salary_deserialized: SalaryStruct = serde_json::from_str(&salary_serialized).unwrap();

}