use crate::structs::SalaryStruct::SalaryStruct;
use crate::enums::DataHandlerError::DataHandlerError;

pub trait DataHandler {
    fn read_data(&self, file_path: &str) -> Result<SalaryStruct, DataHandlerError>;
    fn write_data(&self, file_path: &str, data: &str) -> Result<(), DataHandlerError>;
}