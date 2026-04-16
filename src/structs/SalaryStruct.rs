use serde::{Serialize, Deserialize};
use serde_json::to_string;

#[derive(Serialize, Deserialize)]
pub struct SalaryStruct {
    pub salary: f64,
    pub weight: f64,
}

impl SalaryStruct {
    pub fn new(_salary: f64, _weight: f64) -> Self {
        Self 
        {
            salary: _salary,
            weight: _weight,
        }
    }

        pub fn calculate_extra(&self, _hours: f64) -> f64 {
        self.salary / 168.0 * _hours * self.weight
    }
}