//! 纯手写零依赖命令行解析引擎
//! 负责程序启动参数拦截、命令状态机转移及路径安全校验

pub mod parser;
pub mod validator;

pub use parser::{ArgParser, CliCommand, EngineConfig};
pub use validator::SystemValidator;