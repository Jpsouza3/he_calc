use crate::{structs::salary_struct::SalaryStruct, traits::data_handler::DataHandler};
use crate::{enums::data_handler_error::DataHandlerError};

pub struct JsonDataHandler;

impl DataHandler for JsonDataHandler {
    fn read_data(&self, file_path: &str) -> Result<SalaryStruct, DataHandlerError> {
        let data = std::fs::read_to_string(file_path)?; // vira Io automaticamente
        let salary_struct: SalaryStruct = serde_json::from_str(&data)?; // vira Json automaticamente
        Ok(salary_struct)
    }

    fn write_data(&self, file_path: &str, data: &str) -> Result<(), DataHandlerError> {
        std::fs::write(file_path, data)?;
        Ok(())
    }
}