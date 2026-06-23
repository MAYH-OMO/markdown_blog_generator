use std::env;

/// 引擎的运行模式定义
#[derive(Debug, PartialEq)]
pub enum CliCommand {
    /// 全量构建模式
    Build,
    /// 纯后端本地网络服务与检索引擎模式
    Serve,
    /// 触发纯文本布尔检索
    Search(String),
    /// 显示帮助信息
    Help,
    /// 显示版本信息
    Version,
}

/// 引擎全局上下文配置
#[derive(Debug)]
pub struct EngineConfig {
    pub command: CliCommand,
    pub source_dir: String,
    pub output_dir: String,
    pub port: u16,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            command: CliCommand::Help,
            source_dir: String::from("content"),
            output_dir: String::from("public"),
            port: 8080,
        }
    }
}

pub struct ArgParser;

impl ArgParser {
    /// 核心状态机迭代器解析
    pub fn parse_args() -> Result<EngineConfig, String> {
        let args: Vec<String> = env::args().collect();
        let mut config = EngineConfig::default();
        
        if args.len() < 2 {
            config.command = CliCommand::Help;
            return Ok(config);
        }

        // 解析主命令
        match args[1].as_str() {
            "build" => config.command = CliCommand::Build,
            "serve" => config.command = CliCommand::Serve,
            "search" => {
                if args.len() < 3 {
                    return Err("⚠️ 错误: 'search' 命令缺少搜索关键词参数。".to_string());
                }
                config.command = CliCommand::Search(args[2].clone());
                return Ok(config); // Search 模式下忽略后续构建参数
            }
            "--help" | "-h" => {
                config.command = CliCommand::Help;
                return Ok(config);
            }
            "--version" | "-v" => {
                config.command = CliCommand::Version;
                return Ok(config);
            }
            _ => return Err(format!("⚠️ 未知指令: '{}'", args[1])),
        }

        // 解析附加控制标志位 (Flags & Options)
        let mut i = 2;
        while i < args.len() {
            match args[i].as_str() {
                "--source" | "-s" => {
                    if i + 1 < args.len() {
                        config.source_dir = args[i + 1].clone();
                        i += 2;
                    } else {
                        return Err("⚠️ 缺少 --source 目录参数".to_string());
                    }
                }
                "--output" | "-o" => {
                    if i + 1 < args.len() {
                        config.output_dir = args[i + 1].clone();
                        i += 2;
                    } else {
                        return Err("⚠️ 缺少 --output 目录参数".to_string());
                    }
                }
                "--port" | "-p" => {
                    if i + 1 < args.len() {
                        config.port = args[i + 1].parse::<u16>()
                            .map_err(|_| "⚠️ --port 必须是 1024-65535 之间的有效数字")?;
                        i += 2;
                    } else {
                        return Err("⚠️ 缺少 --port 端口参数".to_string());
                    }
                }
                other => return Err(format!("⚠️ 无法识别的参数: {}", other)),
            }
        }

        Ok(config)
    }

    pub fn print_help() {
        println!("===============================================");
        println!("🧠 Zhihui Weike Engine - 本地知识可视化原型系统");
        println!("===============================================");
        println!("用法: zhihui_weike_engine <COMMAND> [OPTIONS]");
        println!("\n命令:");
        println!("  build     全量编译 Markdown，构建底层 B+ 树索引");
        println!("  serve     启动原生多线程 TCP 预览服务器");
        println!("  search    <KEYWORD> 触发纯后端内存索引检索");
        println!("\n选项:");
        println!("  -s, --source <DIR>   设置知识库源码路径 (默认: content)");
        println!("  -o, --output <DIR>   设置底层索引输出路径 (默认: public)");
        println!("  -p, --port <PORT>    设置预览服务器端口 (默认: 8080)");
        println!("  -h, --help           显示此帮助信息");
        println!("  -v, --version        显示版本号");
    }
}