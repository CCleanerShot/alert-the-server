use std::error::Error;

pub fn utils_result_string_to_u16(str: Option<String>) -> Result<u16, Box<dyn Error>> {
    match str {
        None => Err(format!("value is missing").into()),
        Some(val) => Ok(val.parse::<u16>()?),
    }
}
