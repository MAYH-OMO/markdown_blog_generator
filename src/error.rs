use std::fmt;
use std::io;

/// 系统全局运行期异常枚举
#[derive(Debug)]
pub enum EngineError {
    /// 文件系统或底层 I/O 读写错误
    Io(io::Error),
    /// Markdown 词法分析与 AST 构建失败
    ParseError(String),
    /// 底层 B+ 树或 WAL 预写式日志写入异常
    StorageError(String),
    /// TCP/IP 网络层绑定或并发阻塞异常
    NetworkError(String),
    /// 非法的终端输入参数
    CliError(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Io(err) => write!(f, "磁盘 I/O 异常: {}", err),
            EngineError::ParseError(msg) => write!(f, "语法解析异常: {}", msg),
            EngineError::StorageError(msg) => write!(f, "存储引擎异常: {}", msg),
            EngineError::NetworkError(msg) => write!(f, "网络协议栈异常: {}", msg),
            EngineError::CliError(msg) => write!(f, "命令行执行异常: {}", msg),
        }
    }
}

/// 实现标准库的 Error 特征，以便与其他库无缝衔接
impl std::error::Error for EngineError {}

/// 自动类型转换：将原生的 std::io::Error 隐式转换为 EngineError
impl From<io::Error> for EngineError {
    fn from(error: io::Error) -> Self {
        EngineError::Io(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn test_error_conversion_and_display() {
        let io_err = io::Error::new(ErrorKind::NotFound, "file missing");
        let engine_err: EngineError = io_err.into();
        
        let display_str = format!("{}", engine_err);
        assert!(display_str.contains("磁盘 I/O 异常"));
        assert!(display_str.contains("file missing"));
    }
}