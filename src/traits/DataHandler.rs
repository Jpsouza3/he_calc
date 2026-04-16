use crate::structs::SalaryStruct::SalaryStruct;

pub trait DataHandler {
    fn read_data(&self, file_path: &str) -> Result<SalaryStruct, Box<dyn std::error::Error>>;
    fn write_data(&self, file_path: &str, data: &str) -> Result<(), Box<dyn std::error::Error>>;

}
