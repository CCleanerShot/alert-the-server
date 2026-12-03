use crate::log::enums::LogLevel;

pub mod enums;

pub fn log(level: LogLevel, msg: &str) -> () {
    let prefix = match level {
        LogLevel::NONE => ">",
        LogLevel::WARN => "?",
        LogLevel::ERR => "!",
    };

    println!("{} {}", prefix, msg)
}
