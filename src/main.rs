use crate::structs::json_data_handler::JsonDataHandler;
use crate::structs::salary_struct::SalaryStruct;
use crate::traits::data_handler::DataHandler;
use clap::Command;
use clap::{Arg};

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
    .subcommand(Command::new("data")
        .about("Handles the data")
        .arg(
            Arg::new("salary")
                .short('s')
                .long("salary")
                .value_parser(clap::value_parser!(f64))
                .required(true)
                .help("The salary of the employee"))
        .arg(
            Arg::new("weight")
                .short('w')
                .long("weight")
                .value_parser(clap::value_parser!(f64))
                .required(true)
                .help("The weight of the extra hours")))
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

        println!("Salary: {:.2}", salary_struct.salary);
        println!("Extra: {:.2}", extra );
        println!("Total: {:.2}", salary_struct.salary + extra);

    }

    if let Some(sub) = matches.subcommand_matches("data") {
        if sub.contains_id("salary") && sub.contains_id("weight") {
            let salary: f64 = *sub.get_one::<f64>("salary").unwrap();
            let weight: f64 = *sub.get_one::<f64>("weight").unwrap();

            let salary_struct = SalaryStruct::new(salary, weight);
            let json_data = serde_json::to_string(&salary_struct).unwrap();

            let json_handler = JsonDataHandler;
            match json_handler.write_data("data.json", &json_data) {
                Ok(_) => println!("Data written to data.json successfully."),
                Err(e) => println!("Failed to write data: {}", e),
            }
        } else {
            println!("Both salary and weight arguments are required for the data subcommand.");
        }
    }
}