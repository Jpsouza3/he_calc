use crate::structs::salary_struct::SalaryStruct;
use crate::enums::data_handler_error::DataHandlerError;

pub trait DataHandler {
    fn read_data(&self, file_path: &str) -> Result<SalaryStruct, DataHandlerError>;
    fn write_data(&self, file_path: &str, data: &str) -> Result<(), DataHandlerError>;
}