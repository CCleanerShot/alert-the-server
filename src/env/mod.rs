use std::env;
use std::error::Error;
use std::path::PathBuf;

use crate::config::Config;
use crate::utils::utils_result_string_to_u16;

pub fn load_env(config: &mut Config) -> Result<PathBuf, Box<dyn Error>> {
    let value = dotenvy::dotenv();

    match value {
        Ok(buf) => {
            let host = env::var("SERVER_HOST").ok();
            config.merge_host(&host)?;
            let msg = env::var("ALERT_MESSAGE").ok();
            config.merge_msg(&msg)?;
            let port = utils_result_string_to_u16(env::var("SERVER_PORT").ok()).ok();
            config.merge_port(&port)?;
            Ok(buf)
        }

        Err(err) => Err(err.into()),
    }
}
