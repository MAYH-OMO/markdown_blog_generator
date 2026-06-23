use std::path::Path;

/// 全局系统校验器，确保核心资源就绪且无目录越权风险
pub struct SystemValidator;

impl SystemValidator {
    /// 校验源目录是否存在并可读
    pub fn validate_source_dir(path: &str) -> Result<(), String> {
        let p = Path::new(path);
        if !p.exists() {
            return Err(format!("系统异常: 知识库数据源目录 '{}' 不存在", path));
        }
        if !p.is_dir() {
            return Err(format!("系统异常: '{}' 不是一个有效的目录", path));
        }
        Ok(())
    }

    /// 校验端口安全性
    pub fn validate_port(port: u16) -> Result<(), String> {
        if port < 1024 {
            return Err(format!("安全异常: 端口 {} 为系统保留端口，建议使用 1024 以上的端口", port));
        }
        Ok(())
    }

    /// 预防目录穿越攻击的路径混淆校验
    pub fn is_safe_path(path: &str) -> bool {
        !path.contains("..") && !path.starts_with('/')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_safety() {
        assert!(SystemValidator::is_safe_path("docs/notes.md"));
        assert!(!SystemValidator::is_safe_path("../etc/passwd"));
        assert!(!SystemValidator::is_safe_path("/root/secret"));
    }

    #[test]
    fn test_port_validation() {
        assert!(SystemValidator::validate_port(80).is_err());
        assert!(SystemValidator::validate_port(8080).is_ok());
    }
}