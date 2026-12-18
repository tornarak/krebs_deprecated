use std::error::Error;

use super::{Module, Region};

pub trait ProcMap {
    fn get_regions(&self) -> Result<Vec<Region>, Box<dyn Error>>;
    fn get_modules(&self) -> Result<Vec<Module>, Box<dyn Error>>;
}
