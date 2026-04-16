use crate::{structs::SalaryStruct::SalaryStruct, traits::DataHandler::DataHandler};

pub struct JsonDataHandler;

impl DataHandler for JsonDataHandler {
    fn read_data(&self, file_path: &str) -> Result<SalaryStruct, Box<dyn std::error::Error>> {
        let data = std::fs::read_to_string(file_path)?;
        let salary_struct: SalaryStruct = serde_json::from_str(&data)?;
        Ok(salary_struct)
    }

    fn write_data(&self, file_path: &str, data: &str) -> Result<(), Box<dyn std::error::Error>> {
        std::fs::write(file_path, data)?;
        Ok(())
    }
}