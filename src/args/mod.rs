use std::error::Error;

use clap::Parser;

use crate::config::Config;

#[derive(Parser)]
pub struct Cli {
    #[arg(long)]
    host: Option<String>,

    #[arg(long)]
    msg: Option<String>,

    #[arg(long)]
    port: Option<u16>,
}

pub fn load_args(config: &mut Config) -> Result<Cli, Box<dyn Error>> {
    let cli_result = Cli::try_parse();

    match cli_result {
        Err(err) => Err(err.into()),

        Ok(cli) => {
            config.merge_host(&cli.host)?;
            config.merge_msg(&cli.msg)?;
            config.merge_port(&cli.port)?;
            Ok(cli)
        }
    }
}
