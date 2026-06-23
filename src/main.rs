mod analyzer;
mod cli;
mod error;
mod network;
mod parser;
mod storage;

use analyzer::KnowledgeGraph;
use cli::{ArgParser, CliCommand, SystemValidator};
use error::EngineError;
use network::LiveServer;
use parser::{HtmlEmitter, MarkdownParser};
use storage::{LogEntry, SearchEngine, WriteAheadLog};

use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use regex::Regex;

fn main() {
    // 捕获并处理所有系统级 Panic 与 Error
    if let Err(e) = run_engine() {
        eprintln!("\n❌ 引擎运行期发生致命异常: {}", e);
        std::process::exit(1);
    }
}

fn run_engine() -> Result<(), EngineError> {
    // 1. 纯手写零依赖命令行解析
    let config = ArgParser::parse_args().map_err(EngineError::CliError)?;

    if config.command == CliCommand::Help {
        ArgParser::print_help();
        return Ok(());
    }

    if config.command == CliCommand::Version {
        println!("Zhihui Weike Core Engine v0.1.0 - 纯后端硬核系统原型");
        return Ok(());
    }

    // 2. 核心校验体系拦截
    SystemValidator::validate_source_dir(&config.source_dir).map_err(EngineError::CliError)?;
    SystemValidator::validate_port(config.port).map_err(EngineError::CliError)?;

    // 3. 状态机路由分发
    match config.command {
        CliCommand::Build => {
            println!("⚙️ 启动知识可视化引擎全量构建流水线...");
            build_knowledge_base(&config.source_dir, &config.output_dir)?;
            println!("🎉 Zhihui Weike 知识库静态实例与底层索引全部构建完毕！");
        }
        CliCommand::Search(keyword) => {
            // CLI 检索引擎：在内存中极速重构倒排索引并命中目标
            println!("🔍 正在挂载底层 B+ 树索引并执行布尔检索引擎...");
            let engine = build_search_index_in_memory(&config.source_dir)?;
            let results = engine.search(&keyword);
            
            println!("======================================");
            println!("🎯 搜索关键词: [{}]", keyword);
            if results.is_empty() {
                println!("📭 数据库中未匹配到相关结果。");
            } else {
                println!("✅ 命中目标！按照 TF-IDF 倒排得分降序排列：");
                for hit in results {
                    println!("  👉 文档ID: {:<15} | 权重得分: {:.4}", hit.doc_id, hit.score);
                }
            }
            println!("======================================");
        }
        CliCommand::Serve => {
            // 拉起原生 TCP 监听与 MPSC 线程池
            let server = LiveServer::new(config.port, &config.output_dir);
            server.run();
        }
        _ => {}
    }

    Ok(())
}

/// 执行全量知识库编译流转
fn build_knowledge_base(source_dir: &str, output_dir: &str) -> Result<(), EngineError> {
    fs::create_dir_all(output_dir)?;

    let mut wal = WriteAheadLog::new(output_dir)?;
    let mut search_engine = SearchEngine::new();
    let mut graph_engine = KnowledgeGraph::new();

    // 简单的双链提取正则，用于构建知识图谱
    let link_regex = Regex::new(r"\[\[(.*?)\]\]").unwrap();

    for entry in WalkDir::new(source_dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
            let doc_id = path.file_stem().unwrap().to_string_lossy().to_string();
            let content = fs::read_to_string(path)?;

            // 1. 写入 WAL 预写式日志保证系统崩溃可恢复
            wal.append(LogEntry::InsertDoc(doc_id.clone(), path.to_string_lossy().to_string()))?;

            // 2. 启动词法解析与 AST 构建
            let parser = MarkdownParser::new(&content);
            let ast_doc = parser.parse();

            // 3. 将 AST 转换为 HTML
            let html_output = HtmlEmitter::emit_document(&ast_doc);
            
            // 添加 2026 年的时间戳和样式外壳
            let final_html = wrap_html(&doc_id, &html_output);
            let output_path = Path::new(output_dir).join(format!("{}.html", doc_id));
            fs::write(output_path, final_html)?;

            // 4. 将内容压入 TF-IDF 检索引擎底层 B+ 树
            search_engine.index_document(&doc_id, &content);

            // 5. 提取图谱节点并注入 Tarjan 算法分析图
            for cap in link_regex.captures_iter(&content) {
                let target = cap[1].trim();
                if !target.is_empty() {
                    graph_engine.add_edge(&doc_id, target);
                }
            }

            println!("✅ 成功编译、索引并提取拓扑: {}.md", doc_id);
        }
    }

    // 执行进阶算法压测与分析
    println!("\n🧠 [算法层] 正在运行 Tarjan 算法检测知识闭环...");
    let sccs = graph_engine.find_scc();
    println!("  -> 检测到 {} 个强连通分量 (知识闭环群组)。", sccs.len());

    println!("🧠 [算法层] 正在执行 PageRank 计算核心节点权重...");
    let ranks = graph_engine.compute_pagerank(20, 0.85);
    let mut rank_vec: Vec<_> = ranks.into_iter().collect();
    rank_vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    
    println!("  -> Top 3 核心影响力知识节点:");
    for (i, (node, score)) in rank_vec.into_iter().take(3).enumerate() {
        println!("     {}. [{}] 权重: {:.4}", i + 1, node, score);
    }
    println!();

    Ok(())
}

/// 快速在内存中构建用于 CLI 检索的 B+ 树索引
fn build_search_index_in_memory(source_dir: &str) -> Result<SearchEngine, EngineError> {
    let mut search_engine = SearchEngine::new();
    for entry in WalkDir::new(source_dir).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md") {
            let doc_id = path.file_stem().unwrap().to_string_lossy().to_string();
            let content = fs::read_to_string(path)?;
            search_engine.index_document(&doc_id, &content);
        }
    }
    Ok(search_engine)
}

/// 注入静态外壳
fn wrap_html(title: &str, content: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <title>{}</title>
    <style>
        body {{ font-family: 'Segoe UI', sans-serif; max-width: 800px; margin: 40px auto; line-height: 1.6; color: #333; }}
        .knowledge-node {{ color: #e74c3c; font-weight: bold; text-decoration: none; border-bottom: 1px dashed #e74c3c; }}
        pre {{ background: #282c34; color: #abb2bf; padding: 15px; border-radius: 5px; }}
        footer {{ margin-top: 50px; text-align: center; color: #777; font-size: 0.9em; border-top: 1px solid #eee; padding-top: 20px; }}
    </style>
</head>
<body>
    <h1>Zhihui Weike 知识流引擎</h1>
    <article>{}</article>
    <footer>&copy; 2026 Zhihui Weike Core Engine.</footer>
</body>
</html>"#,
        title, content
    )
}